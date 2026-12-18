package fluidnetwork

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// readmePair matches a fenced go program and the fenced text block that follows it.
var readmePair = regexp.MustCompile("(?s)```go\n((?:[^`]|`[^`]|``[^`])*)```\n\n```text\n((?:[^`]|`[^`]|``[^`])*)```")

// readmeFunctions are the functions that have a section in go/README.md.
var readmeFunctions = []string{
	"HazenWilliamsResistance", "HazenWilliamsLoss", "Reynolds", "DarcyFrictionFactor", "DarcyWeisbachLoss",
	"ManningLoss", "MinorLoss", "PipeLoss", "PumpCurveOnePoint", "PumpCurveThreePoints", "PumpGain",
	"EmitterFlow", "PressureDemand", "TankArea", "TankVolume", "TankStep", "PatternFactor", "GgaSolve",
	"EpsRun", "InpCounts", "InpRead", "FlowUnitFactor", "WorkLen", "CheckSlices",
}

// Given the page go/README.md, when each function section is read, then it has every part of the form.
func TestReadmeFunctionSections(t *testing.T) {
	page := docsRead(t, "README.md")
	parts := []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"}
	for _, name := range readmeFunctions {
		_, rest, found := strings.Cut(page, "\n### `"+name+"`\n")
		if !found {
			t.Fatalf("README.md has no section for %s", name)
		}
		section, _, _ := strings.Cut(rest, "\n### ")
		section, _, _ = strings.Cut(section, "\n## ")
		for _, part := range parts {
			if !strings.Contains(section, part) {
				t.Errorf("section %s has no %s", name, part)
			}
		}
		if !readmePair.MatchString(section) {
			t.Errorf("section %s has no example with its output", name)
		}
	}
}

// Given each example of go/README.md, when the program runs, then its output equals the text block after it.
func TestReadmeExamplesRun(t *testing.T) {
	page := docsRead(t, "README.md")
	pairs := readmePair.FindAllStringSubmatch(page, -1)
	if len(pairs) < len(readmeFunctions)+2 {
		t.Fatalf("found %d examples, want at least %d", len(pairs), len(readmeFunctions)+2)
	}
	for i, pair := range pairs {
		t.Run(fmt.Sprintf("example_%02d", i), func(t *testing.T) {
			t.Parallel()
			dir, err := os.MkdirTemp("testdata", "readme_")
			if err != nil {
				t.Fatal(err)
			}
			t.Cleanup(func() {
				if rmErr := os.RemoveAll(dir); rmErr != nil {
					t.Error(rmErr)
				}
			})
			if err = os.WriteFile(filepath.Join(dir, "main.go"), []byte(pair[1]), 0o600); err != nil {
				t.Fatal(err)
			}
			cmd := exec.Command("go", "run", ".")
			cmd.Dir = dir
			out, err := cmd.CombinedOutput()
			if err != nil {
				t.Fatalf("go run failed: %v\n%s", err, out)
			}
			if string(out) != pair[2] {
				t.Fatalf("example output differs.\nprinted:\n%s\npage:\n%s", out, pair[2])
			}
		})
	}
}
