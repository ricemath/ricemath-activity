package activity

import (
	"go/doc"
	"go/parser"
	"go/token"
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
	entries := regexp.MustCompile(`"[a-z_]+": ([A-Za-z]+)(?:\[float64\])?,`).FindAllStringSubmatch(ports[1], -1)
	if len(entries) != 29 {
		t.Fatalf("function map: got %d entries, want 29", len(entries))
	}
	for _, entry := range entries {
		if !strings.Contains(guide, "`"+entry[1]+"`") {
			t.Errorf("guide lacks %s", entry[1])
		}
	}
}
