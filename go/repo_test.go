package activity

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoPath returns the path of rel, a path from the repository root (the parent folder of go/).
// When the path does not exist, the test fails if RICEMATH_REPO_TESTS is 1, else it is skipped.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	path := filepath.Join("..", filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: not found (%v)", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

// repoFile reads the file rel of the repository.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	return data
}

// repoDir returns the folder rel of the repository as a file system.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}
