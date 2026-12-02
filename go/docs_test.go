package activity

import (
	"go/ast"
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
	guide := docsRead(t, "../docs/go.md")
	source := docsRead(t, "example_test.go")
	positions := token.NewFileSet()
	file, err := parser.ParseFile(positions, "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	var outputs []string
	for _, declaration := range file.Decls {
		function, ok := declaration.(*ast.FuncDecl)
		if !ok || function.Body == nil {
			continue
		}
		body := source[positions.Position(function.Body.Pos()).Offset:positions.Position(function.Body.End()).Offset]
		_, marked, ok := strings.Cut(body, "// docs:start\n")
		if !ok {
			continue
		}
		code, rest, ok := strings.Cut(marked, "// docs:end")
		if !ok {
			t.Fatalf("%s: missing docs:end", function.Name.Name)
		}
		block := "```go\n" + docsUnindent(code) + "\n```"
		if !strings.Contains(guide, block) {
			t.Errorf("%s: guide lacks marked Go block", function.Name.Name)
		}
		_, output, ok := strings.Cut(rest, "// Output:\n")
		if !ok {
			t.Fatalf("%s: missing Output", function.Name.Name)
		}
		outputs = append(outputs, docsOutputLines(output))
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

func docsOutputLines(output string) string {
	var lines []string
	for _, line := range strings.Split(output, "\n") {
		text, found := strings.CutPrefix(strings.TrimSpace(line), "//")
		if !found {
			break
		}
		lines = append(lines, strings.TrimPrefix(text, " "))
	}
	return strings.Join(lines, "\n")
}

func docsCheckOutput(t *testing.T, guide, marker, output, want string) {
	t.Helper()
	if output != want {
		gotLines, wantLines := strings.Split(output, "\n"), strings.Split(want, "\n")
		firstLine := strings.Count(guide[:strings.Index(guide, marker)+len(marker)], "\n") + 1
		for i := range max(len(gotLines), len(wantLines)) {
			got, expected := "<missing>", "<missing>"
			if i < len(gotLines) {
				got = gotLines[i]
			}
			if i < len(wantLines) {
				expected = wantLines[i]
			}
			if got != expected {
				t.Errorf("../docs/go.md:%d: got %q, want %q", firstLine+i, got, expected)
			}
		}
	}
}

// Given the existing Rust-to-Go map, every Go function must appear in the API table.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	guide := docsRead(t, "../docs/go.md")
	source := docsRead(t, "wilson_test.go")
	_, source, found := strings.Cut(source, "func TestEveryRustFunctionHasAGoFunction(")
	if !found {
		t.Fatal("missing Rust-to-Go function test")
	}
	_, source, found = strings.Cut(source, "ports := map[string]any{")
	if !found {
		t.Fatal("missing ports map")
	}
	source, _, found = strings.Cut(source, "\n\t}")
	if !found {
		t.Fatal("missing ports map closing brace")
	}
	entries := regexp.MustCompile(`"[a-z_]+": ([A-Za-z]+)(?:\[float64\])?,`).FindAllStringSubmatch(source, -1)
	if len(entries) != 29 {
		t.Fatalf("function map: got %d entries, want 29", len(entries))
	}
	for _, entry := range entries {
		if !strings.Contains(guide, "`"+entry[1]+"`") {
			t.Errorf("guide lacks %s", entry[1])
		}
	}
}
