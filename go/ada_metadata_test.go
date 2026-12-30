package activity

import (
	"os"
	"strings"
	"testing"
)

// TestAdaPackageFields checks that the Ada index fields in ada/alire.toml have their final values.
// When the ada folder is not there (a copy of go/ alone), the test prints a message and passes.
// When the folder is there and alire.toml is absent or wrong, the test fails.
func TestAdaPackageFields(t *testing.T) {
	if _, err := os.Stat(repoPath0("ada")); err != nil {
		t.Logf("ada folder not in this copy of the repository: skipping the Ada package fields check")
		return
	}
	data, err := os.ReadFile(repoPath0("ada/alire.toml"))
	if err != nil {
		t.Fatalf("read alire.toml: %v", err)
	}
	text := string(data)
	want := []string{
		`authors = ["Kevin J. Rice"]`,
		`maintainers = ["Kevin J. Rice <info@ricemath.com>"]`,
	}
	for _, line := range want {
		if !strings.Contains(text, line+"\n") {
			t.Errorf("ada/alire.toml missing exact line %s", line)
		}
	}
}

// repoPath0 returns the path of rel from the repository root (the parent folder of go/).
func repoPath0(rel string) string {
	return "../" + rel
}
