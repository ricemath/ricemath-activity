package activity

import (
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// Given each go block of go/README.md that a text block follows, when the program runs,
// then its printed output equals the text block.
func TestDocsReadmeExamplesRun(t *testing.T) {
	if testing.Short() {
		t.Skip("runs go programs")
	}
	if _, err := exec.LookPath("go"); err != nil {
		t.Skip("no go tool")
	}
	root, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	pairs := regexp.MustCompile("(?s)```go\n(.*?)\n```\n\n```text\n(.*?)\n```").FindAllStringSubmatch(docsRead(t, "README.md"), -1)
	if len(pairs) < 30 {
		t.Fatalf("found %d example pairs, want at least 30", len(pairs))
	}
	dir := t.TempDir()
	mod := "module docexample\n\ngo 1.24\n\nrequire ricemath.com/activity v0.0.0\n\nrepl" + "ace ricemath.com/activity => " + root + "\n"
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte(mod), 0o600); err != nil {
		t.Fatal(err)
	}
	for i, pair := range pairs {
		code := pair[1]
		if !strings.HasPrefix(code, "package main") {
			var imports []string
			for _, name := range []string{"errors", "fmt", "math"} {
				if strings.Contains(code, name+".") {
					imports = append(imports, "\t"+`"`+name+`"`)
				}
			}
			imports = append(imports, "\tactivity "+`"ricemath.com/activity"`)
			code = "package main\n\nimport (\n" + strings.Join(imports, "\n") + "\n)\n\nfunc main() {\n" + code + "\n}\n"
		}
		if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(code), 0o600); err != nil {
			t.Fatal(err)
		}
		cmd := exec.Command("go", "run", ".")
		cmd.Dir = dir
		cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off")
		got, err := cmd.CombinedOutput()
		if err != nil {
			t.Errorf("example %d does not run: %v\n%s", i+1, err, got)
			continue
		}
		if strings.TrimSuffix(string(got), "\n") != pair[2] {
			t.Errorf("example %d: got %q, want %q", i+1, got, pair[2])
		}
	}
}
