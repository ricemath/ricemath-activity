package activity

import (
	"os"
	"strings"
	"testing"
)

// TestAdaPackageFields checks that the Ada index fields in ada/alire.toml have their final values.
func TestAdaPackageFields(t *testing.T) {
	data, err := os.ReadFile("../ada/alire.toml")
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
