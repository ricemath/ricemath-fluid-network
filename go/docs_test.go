package fluidnetwork

import (
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strconv"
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

func TestDocsReadmeSectionsInOrder(t *testing.T) {
	text := docsRead(t, "README.md")
	heads := []string{
		"# fluidnetwork, for Go", "**Languages:**",
		"## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy",
		"## Release notes", "## Help", "## Technical notes",
	}
	pos := 0
	for _, head := range heads {
		i := strings.Index(text[pos:], head)
		if i < 0 {
			t.Fatalf("go/README.md has no %q after byte %d", head, pos)
		}
		pos += i + len(head)
	}
}

// docsPairs gives each go block of the page with the text block that follows it.
func docsPairs(text string) [][2]string {
	re := regexp.MustCompile("(?s)```go\n(package main\n.*?)```\n\n```text\n(.*?)```")
	var out [][2]string
	for _, m := range re.FindAllStringSubmatch(text, -1) {
		out = append(out, [2]string{m[1], m[2]})
	}
	return out
}

// TestDocsReadmeExamplesRun runs each go program of the page and compares its output with the text block after it.
func TestDocsReadmeExamplesRun(t *testing.T) {
	if testing.Short() {
		t.Skip("runs go programs")
	}
	pairs := docsPairs(docsRead(t, "README.md"))
	if len(pairs) < 25 {
		t.Fatalf("go/README.md has %d runnable examples, want at least 25", len(pairs))
	}
	here, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	mod := "module example.com/demo\n\ngo 1.24\n\nrequire ricemath.com/fluid-network v0.0.0\n\nreplace ricemath.com/fluid-network => " + here + "\n"
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte(mod), 0o600); err != nil {
		t.Fatal(err)
	}
	for i, pair := range pairs {
		sub := filepath.Join(dir, "p"+strconv.Itoa(i))
		if err := os.Mkdir(sub, 0o700); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(sub, "main.go"), []byte(pair[0]), 0o600); err != nil {
			t.Fatal(err)
		}
		cmd := exec.Command("go", "run", "./p"+strconv.Itoa(i))
		cmd.Dir = dir
		cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off")
		out, err := cmd.CombinedOutput()
		if err != nil {
			t.Fatalf("example %d does not run: %v\n%s\n%s", i+1, err, out, pair[0])
		}
		if strings.TrimSpace(string(out)) != strings.TrimSpace(pair[1]) {
			t.Fatalf("example %d: page shows\n%s\nprogram prints\n%s", i+1, pair[1], out)
		}
	}
}

func TestDocsLinksResolve(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	fence := regexp.MustCompile("(?s)```.*?```")
	inline := regexp.MustCompile("`[^`\n]*`")
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := inline.ReplaceAllString(fence.ReplaceAllString(docsRead(t, name), ""), "")
		for _, m := range link.FindAllStringSubmatch(text, -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if _, err := os.Stat(filepath.Clean(target)); err != nil {
				t.Errorf("%s: link %q is not https and not a file in go/", name, target)
			}
		}
	}
}

func TestDocsChangelogTopVersion(t *testing.T) {
	text := docsRead(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("top version of go/CHANGELOG.md is %v, want %s", m, Version)
	}
	if !strings.Contains(text, "go/v<version>") {
		t.Fatal("go/CHANGELOG.md does not name the tag form go/v<version>")
	}
}

func TestDocsNoReplaceLine(t *testing.T) {
	bad := regexp.MustCompile(`replace\s+ricemath\.com/fluid-network|github\.com/ricemath/ricemath-fluid-network-rust/go`)
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range entries {
		if e.IsDir() || e.Name() == "docs_test.go" || strings.HasSuffix(e.Name(), ".tsv") {
			continue
		}
		if bad.MatchString(docsRead(t, e.Name())) {
			t.Errorf("%s names a replace line or the old path", e.Name())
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
