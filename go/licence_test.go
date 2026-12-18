package fluidnetwork

import (
	"bytes"
	"os"
	"path/filepath"
	"testing"
)

// TestLicenceFilesPresent fails when a license file is missing from the
// module directory, or differs from the repository root copy when the
// root copy is reachable.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		got, err := os.ReadFile(filepath.Clean(name))
		if err != nil {
			t.Fatalf("%s is missing from the module directory: %v", name, err)
		}
		if len(got) == 0 {
			t.Fatalf("%s is empty", name)
		}
		root, err := os.ReadFile(filepath.Clean(filepath.Join("..", name)))
		if err != nil {
			continue // module copied alone: no root file to compare
		}
		if !bytes.Equal(got, root) {
			t.Errorf("%s differs from the repository root copy", name)
		}
	}
}
