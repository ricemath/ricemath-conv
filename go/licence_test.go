package conv

import (
	"bytes"
	"os"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and is not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceNames {
		data, err := os.ReadFile(name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: the file is empty", name)
		}
	}
}

// TestLicenceFilesEqualRoot checks that each copy is equal to the file in the repository root.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceNames {
		root := repoFile(t, name)
		copyData, err := os.ReadFile(name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(root, copyData) {
			t.Errorf("%s: the copy in go/ differs from the root file", name)
		}
	}
}
