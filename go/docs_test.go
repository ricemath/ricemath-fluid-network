package fluidnetwork

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

const docsMarker = "<!-- expected output of go/example_test.go -->"

func docsRead(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// docsBlock returns the body of the first fenced block of lang at or after text.
func docsBlock(text, lang string) string {
	_, rest, _ := strings.Cut(text, "```"+lang+"\n")
	body, _, _ := strings.Cut(rest, "```")
	return body
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	example := docsRead(t, "example_test.go")
	goParts := strings.Split(doc, "```go\n")[1:]
	goBlocks := make([]string, len(goParts))
	for i, part := range goParts {
		body, _, _ := strings.Cut(part, "```")
		goBlocks[i] = body
	}
	joined := strings.Join(goBlocks, "\n")
	parts := regexp.MustCompile(`(?s)// docs:start\n(.*?)\s*// docs:end`).FindAllStringSubmatch(example, -1)
	if len(parts) != 2 {
		t.Fatalf("want 2 marked code parts, found %d", len(parts))
	}
	for _, part := range parts {
		lines := strings.Split(part[1], "\n")
		for i, line := range lines {
			lines[i] = strings.TrimLeft(line, "\t ")
		}
		want := strings.Join(lines, "\n")
		have := strings.Split(joined, "\n")
		for i, line := range have {
			have[i] = strings.TrimLeft(line, "\t ")
		}
		if !strings.Contains(strings.Join(have, "\n"), want) {
			t.Fatalf("docs/go.md has no go block with the example code:\n%s", want)
		}
	}
	// The output of the marked examples: ExampleEmitterFlow and Example_errors.
	var want []string
	for _, name := range []string{"func ExampleEmitterFlow()", "func Example_errors()"} {
		_, body, _ := strings.Cut(example, name)
		body, _, _ = strings.Cut(body, "\n}\n")
		_, out, _ := strings.Cut(body, "// Output:\n")
		for _, line := range strings.Split(strings.TrimSpace(out), "\n") {
			want = append(want, strings.TrimPrefix(strings.TrimSpace(line), "// "))
		}
	}
	_, after, found := strings.Cut(doc, docsMarker)
	if !found {
		t.Fatal("docs/go.md has no output marker line")
	}
	have := strings.Split(strings.TrimSpace(docsBlock(after, "text")), "\n")
	if len(have) != len(want) {
		t.Fatalf("output has %d lines, want %d", len(have), len(want))
	}
	for i := range want {
		if have[i] != want[i] {
			t.Fatalf("output line %d: docs/go.md has %q, example has %q", i+1, have[i], want[i])
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	names := []string{
		"Reynolds", "DarcyFrictionFactor", "DarcyWeisbachLoss", "ColebrookFrictionFactor", "ChurchillFrictionFactor",
		"HaalandFrictionFactor", "EmitterFlow", "PressureDemand", "EpsRun", "GgaSolve", "HazenWilliamsLoss",
		"HazenWilliamsResistance", "InpCounts", "InpRead", "FlowUnitFactor", "PipeLoss", "LdltSolve", "ManningLoss",
		"MinorLoss", "WorkLen", "CheckSlices", "PumpCurveOnePoint", "PumpCurveThreePoints", "PumpGain",
		"PumpFlowAtHead", "TankArea", "TankVolume", "TankStep", "PatternFactor", "CurveTankVolume",
		"CurveTankLevel", "TankFillTime", "CurveTankFillTime", "CurveTankStep",
	}
	if len(names) != 34 {
		t.Fatalf("want 34 names, have %d", len(names))
	}
	for _, name := range names {
		if !regexp.MustCompile("`" + name + "`").MatchString(doc) {
			t.Errorf("docs/go.md does not name %s", name)
		}
	}
}
