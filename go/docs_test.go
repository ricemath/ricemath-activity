package activity

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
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
	file, err := parser.ParseFile(token.NewFileSet(), "wilson_test.go", docsRead(t, "wilson_test.go"), 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, declaration := range file.Decls {
		function, ok := declaration.(*ast.FuncDecl)
		if !ok || function.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(function.Body, func(node ast.Node) bool {
			assignment, ok := node.(*ast.AssignStmt)
			if !ok || len(assignment.Lhs) != 1 || len(assignment.Rhs) != 1 {
				return true
			}
			name, ok := assignment.Lhs[0].(*ast.Ident)
			if !ok || name.Name != "ports" {
				return true
			}
			ports, ok := assignment.Rhs[0].(*ast.CompositeLit)
			if !ok {
				t.Fatal("ports is not a map literal")
			}
			for _, element := range ports.Elts {
				pair, ok := element.(*ast.KeyValueExpr)
				if !ok {
					t.Fatal("ports entry has no key")
				}
				value := pair.Value
				if generic, ok := value.(*ast.IndexExpr); ok {
					value = generic.X
				}
				identifier, ok := value.(*ast.Ident)
				if !ok {
					t.Fatal("ports entry has no function name")
				}
				if !strings.Contains(guide, "`"+identifier.Name+"`") {
					t.Errorf("guide lacks %s", identifier.Name)
				}
				count++
			}
			return false
		})
	}
	if count != 29 {
		t.Fatalf("function map: got %d entries, want 29", count)
	}
}
