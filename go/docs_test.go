package activity

import (
	"go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func docsUnindent(text string) string {
	lines := strings.Split(strings.TrimRight(text, "\t \n"), "\n")
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "\t")
	}
	return strings.Join(lines, "\n")
}

// Given the marked examples, their source and output must occur verbatim in the guide.
func TestDocsGoHoldsTheExample(t *testing.T) {
	guide := string(repoFile(t, "docs/go.md"))
	source := docsRead(t, "example_test.go")
	positions := token.NewFileSet()
	file, err := parser.ParseFile(positions, "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	var outputs []string
	for _, example := range doc.Examples(file) {
		body := source[positions.Position(example.Code.Pos()).Offset:positions.Position(example.Code.End()).Offset]
		_, marked, ok := strings.Cut(body, "// docs:start\n")
		if !ok {
			continue
		}
		code, _, ok := strings.Cut(marked, "// docs:end")
		if !ok {
			t.Fatalf("%s: missing docs:end", example.Name)
		}
		block := "```go\n" + docsUnindent(code) + "\n```"
		if !strings.Contains(guide, block) {
			t.Errorf("%s: guide lacks marked Go block", example.Name)
		}
		outputs = append(outputs, strings.TrimSuffix(example.Output, "\n"))
	}
	if len(outputs) != 2 {
		t.Fatalf("marked examples: got %d, want 2", len(outputs))
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	_, output, ok := strings.Cut(guide, marker)
	if !ok {
		t.Fatal("guide lacks expected-output marker and text block")
	}
	output, _, ok = strings.Cut(output, "\n```")
	if !ok {
		t.Fatal("guide has no closing output fence")
	}
	want := strings.Join(outputs, "\n")
	docsCheckOutput(t, guide, marker, output, want)
}

func docsCheckOutput(t *testing.T, guide, marker, output, want string) {
	t.Helper()
	if output == want {
		return
	}
	gotLines, wantLines := strings.Split(output, "\n"), strings.Split(want, "\n")
	firstLine := strings.Count(guide[:strings.Index(guide, marker)+len(marker)], "\n") + 1
	i := 0
	for i < min(len(gotLines), len(wantLines)) && gotLines[i] == wantLines[i] {
		i++
	}
	t.Errorf("docs/go.md:%d: output differs at line %d; got %q, want %q", firstLine+i, i+1, output, want)
}

// Given the existing Rust-to-Go map, every Go function must appear in the API table.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	guide := string(repoFile(t, "docs/go.md"))
	pattern := `(?s)func TestEveryRustFunctionHasAGoFunction\(.*?ports := map\[string\]any\{(.*?)\n\t}`
	ports := regexp.MustCompile(pattern).FindStringSubmatch(docsRead(t, "wilson_test.go"))
	if len(ports) != 2 {
		t.Fatal("missing Rust-to-Go ports map")
	}
	entries := regexp.MustCompile(`"[a-z_]+":\s+([A-Za-z]+)(?:\[float64\])?,`).FindAllStringSubmatch(ports[1], -1)
	if len(entries) != 44 {
		t.Fatalf("function map: got %d entries, want 44", len(entries))
	}
	for _, entry := range entries {
		if !strings.Contains(guide, "`"+entry[1]+"`") {
			t.Errorf("guide lacks %s", entry[1])
		}
	}
}

var docsHeadings = []string{"# activity, for Go", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"}

// Given go/README.md, its sections must occur in the planned order.
func TestDocsReadmeSections(t *testing.T) {
	next := 0
	for _, line := range strings.Split(docsRead(t, "README.md"), "\n") {
		if next < len(docsHeadings) && line == docsHeadings[next] {
			next++
		}
	}
	if next != len(docsHeadings) {
		t.Fatalf("README.md: section %q is missing or out of order", docsHeadings[next])
	}
}

// Given the first marked example, the README program and output must equal it.
func TestDocsReadmeHoldsTheExample(t *testing.T) {
	readme := docsRead(t, "README.md")
	source := docsRead(t, "example_test.go")
	positions := token.NewFileSet()
	file, err := parser.ParseFile(positions, "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	var code, output string
	for _, example := range doc.Examples(file) {
		body := source[positions.Position(example.Code.Pos()).Offset:positions.Position(example.Code.End()).Offset]
		_, marked, ok := strings.Cut(body, "// docs:start\n")
		if !ok {
			continue
		}
		code, _, _ = strings.Cut(marked, "// docs:end")
		output = strings.TrimSuffix(example.Output, "\n")
		break
	}
	if code == "" {
		t.Fatal("no marked example")
	}
	_, goBlock, ok := strings.Cut(readme, "```go\n")
	if !ok {
		t.Fatal("README.md: no go block")
	}
	goBlock, _, _ = strings.Cut(goBlock, "\n```")
	var kept []string
	for _, line := range strings.Split(goBlock, "\n") {
		if strings.HasPrefix(line, "package main") || strings.HasPrefix(line, "func main()") {
			continue
		}
		kept = append(kept, line)
	}
	if !strings.Contains(docsUnindent(strings.Join(kept, "\n")), docsUnindent(code)) {
		t.Error("README.md: go block lacks the first marked example")
	}
	_, text, ok := strings.Cut(readme, "```text\n")
	if !ok {
		t.Fatal("README.md: no text block")
	}
	text, _, _ = strings.Cut(text, "\n```")
	if text != output {
		gotLines, wantLines := strings.Split(text, "\n"), strings.Split(output, "\n")
		i := 0
		for i < min(len(gotLines), len(wantLines)) && gotLines[i] == wantLines[i] {
			i++
		}
		t.Errorf("README.md: output differs at line %d; got %q, want %q", i+1, text, output)
	}
}

// Given the markdown files of go/, every link is relative to a file in go/ or is https.
func TestDocsLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(docsRead(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") {
				t.Errorf("%s: link %q is not https", name, target)
				continue
			}
			target, _, _ = strings.Cut(target, "#")
			if _, err := os.Stat(filepath.Clean(target)); err != nil {
				t.Errorf("%s: link %q: %v", name, m[1], err)
			}
		}
	}
}

// Given the changelog, its top version must equal Version and it names the tag form.
func TestDocsChangelogVersion(t *testing.T) {
	text := docsRead(t, "CHANGELOG.md")
	top := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(top) < 2 || top[1] != Version {
		t.Fatalf("CHANGELOG.md: top version %v, want %s", top, Version)
	}
	if !strings.Contains(text, "go/v<version>") {
		t.Error("CHANGELOG.md: tag form go/v<version> missing")
	}
}

// Given the files of go/, none names a replace line for this module.
func TestDocsNoReplaceLine(t *testing.T) {
	bad := []string{"replace " + "ricemath.com/activity", "github.com/ricemath/ricemath-activity-rust" + "/go"}
	root := os.DirFS(".")
	err := fs.WalkDir(root, ".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || path == "docs_test.go" {
			return err
		}
		if !strings.HasSuffix(path, ".md") && !strings.HasSuffix(path, ".go") && !strings.HasSuffix(path, ".mod") {
			return nil
		}
		data, readErr := fs.ReadFile(root, path)
		if readErr != nil {
			return readErr
		}
		for _, text := range bad {
			if strings.Contains(string(data), text) {
				t.Errorf("%s names %q", path, text)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
