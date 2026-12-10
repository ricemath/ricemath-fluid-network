package fluidnetwork

import (
	"bytes"
	"os"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesExist checks that each licence file is in the module folder and is not empty.
func TestLicenceFilesExist(t *testing.T) {
	for _, name := range licenceNames {
		data, err := os.ReadFile(name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: empty", name)
		}
	}
}

// TestLicenceFilesEqualRepositoryRoot checks that each copy is equal to the root file.
func TestLicenceFilesEqualRepositoryRoot(t *testing.T) {
	for _, name := range licenceNames {
		want := repoFile(t, name)
		got, err := os.ReadFile(name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(got, want) {
			t.Errorf("%s: differs from the repository root file", name)
		}
	}
}
