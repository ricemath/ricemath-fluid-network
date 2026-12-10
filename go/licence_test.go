package fluidnetwork

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesExist checks that each licence file is in the module folder and is not empty.
func TestLicenceFilesExist(t *testing.T) {
	for _, name := range licenceNames {
		data, err := readHere(name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: empty", name)
		}
	}
}

// readHere reads a file of the module folder through a root, so the name cannot leave the folder.
func readHere(name string) ([]byte, error) {
	root, err := os.OpenRoot(".")
	if err != nil {
		return nil, err
	}
	data, err := fs.ReadFile(root.FS(), name)
	if cerr := root.Close(); err == nil {
		err = cerr
	}
	return data, err
}

// TestLicenceFilesEqualRepositoryRoot checks that each copy is equal to the root file.
func TestLicenceFilesEqualRepositoryRoot(t *testing.T) {
	for _, name := range licenceNames {
		want := repoFile(t, name)
		got, err := readHere(name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(got, want) {
			t.Errorf("%s: differs from the repository root file", name)
		}
	}
}
