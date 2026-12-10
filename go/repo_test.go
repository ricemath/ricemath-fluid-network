package fluidnetwork

import (
	"bytes"
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot finds the module folder (the first folder upward with a go.mod) and returns its parent folder.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod not found above the test folder")
		}
		dir = parent
	}
}

// repoMissing fails the test (RICEMATH_REPO_TESTS=1) or skips it when a repository path does not exist.
func repoMissing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: missing in the repository", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads the file rel (a path from the repository root) and skips or fails when it does not exist.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(repoRoot(t), filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel)
	}
	return data
}

// TestTestdataEqualsRepositoryFixtures checks that each copy in testdata is equal to its repository file.
func TestTestdataEqualsRepositoryFixtures(t *testing.T) {
	for _, pair := range [][2]string{{"testdata/fixtures", "tests/fixtures"}, {"testdata/data", "tests/data"}} {
		repo := repoDir(t, pair[1])
		entries, err := os.ReadDir(pair[0])
		if err != nil {
			t.Fatal(err)
		}
		for _, entry := range entries {
			want, err := fs.ReadFile(repo, entry.Name())
			if err != nil {
				t.Fatal(err)
			}
			got, err := os.ReadFile(filepath.Join(pair[0], entry.Name()))
			if err != nil {
				t.Fatal(err)
			}
			if !bytes.Equal(got, want) {
				t.Errorf("%s differs from %s/%s", filepath.Join(pair[0], entry.Name()), pair[1], entry.Name())
			}
		}
	}
}

// repoDir returns the folder rel (a path from the repository root) and skips or fails when it does not exist.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if info, err := os.Stat(path); err != nil || !info.IsDir() {
		repoMissing(t, rel)
	}
	return os.DirFS(path)
}
