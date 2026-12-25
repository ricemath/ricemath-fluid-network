package fluidnetwork

// Replay of tests/data/uncertain_reference.tsv and the Rust parity cases of tests/uncertain.rs
// for the Go uncertain functions. The module copy of the table is go/testdata/data/.

import (
	"bytes"
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

const referenceCopy = "testdata/data/uncertain_reference.tsv"

func referenceList(t *testing.T, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, ",")
	out := make([]float64, len(parts))
	for i, p := range parts {
		v, err := strconv.ParseFloat(p, 64)
		if err != nil {
			t.Fatal(err)
		}
		out[i] = v
	}
	return out
}

// closeTo is the comparison of tests/uncertain.rs: relative, with a floor of 1e-300.
func closeTo(a, b, tol float64) bool {
	return math.Abs(a-b) <= tol*math.Max(math.Max(math.Abs(a), math.Abs(b)), 1e-300)
}

// Scenario Reference fixture consistency: the module copy equals the repository source.
func TestUncertainReferenceCopyEqualsSource(t *testing.T) {
	source := repoFile(t, "tests/data/uncertain_reference.tsv")
	copyData := docsRead(t, referenceCopy)
	if !bytes.Equal(source, []byte(copyData)) {
		t.Fatal("go/testdata/data/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}

// Scenario Reference table replay: gradients with exact inputs agree at 1e-9 relative.
func TestUncertainReferenceReplay(t *testing.T) {
	text := docsRead(t, referenceCopy)
	rows, skipped := 0, 0
	for _, line := range strings.Split(text, "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		c := strings.Split(line, "\t")
		k, err := strconv.Atoi(c[1])
		if err != nil {
			t.Fatal(err)
		}
		x, want := referenceList(t, c[2]), referenceList(t, c[3])
		sd := make([]float64, len(x))
		var got []float64
		var std float64
		switch c[0] {
		case "hazen_williams_resistance":
			p, err := HazenWilliamsResistancePropagate(x, sd, nil)
			if err != nil || !p.Available() {
				t.Fatalf("%s: %v", c[0], err)
			}
			got, std = p.Gradient, p.StdDev
		case "hazen_williams_loss", "manning_loss":
			f := HazenWilliamsLossPropagate[float64]
			if c[0] == "manning_loss" {
				f = ManningLossPropagate[float64]
			}
			p, err := f(x, sd, nil)
			if err != nil || !p[k].Available() {
				t.Fatalf("%s: %v", c[0], err)
			}
			got, std = p[k].Gradient, p[k].StdDev
		default:
			// No Go uncertain form exists for this function (emitter_flow is not ported).
			skipped++
			continue
		}
		if std != 0 || len(got) != len(want) {
			t.Fatalf("%s k %d: std_dev %v, %d components", c[0], k, std, len(got))
		}
		for i := range want {
			if !closeTo(got[i], want[i], 1e-9) {
				t.Fatalf("%s k %d component %d: %v want %v", c[0], k, i, got[i], want[i])
			}
		}
		rows++
	}
	if rows != 60 || skipped != 24 {
		t.Fatalf("replayed %d rows, skipped %d", rows, skipped)
	}
}

func identity(n int) [][]float64 {
	m := make([][]float64, n)
	for i := range m {
		m[i] = make([]float64, n)
		m[i][i] = 1
	}
	return m
}

// Scenario Complete Rust parity: the errors of bad_std_dev_and_bad_matrix_are_errors.
func TestUncertainRustParityErrors(t *testing.T) {
	x := []float64{0.07, 120, 0.35, 0.013}
	for _, bad := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := ManningLossPropagate(x, []float64{0, bad, 0, 0}, nil)
		var se *InvalidStdDevError
		if !errors.As(err, &se) || se.Name != "length" {
			t.Fatalf("std_dev %v: %v", bad, err)
		}
		if _, err := NewMeasured(1.0, bad); err == nil {
			t.Fatalf("NewMeasured accepted %v", bad)
		}
	}
	sd := make([]float64, 4)
	asym := identity(4)
	asym[0][1] = 0.3
	diag := identity(4)
	diag[1][1] = 2
	notPSD := identity(4)
	for _, ij := range [][2]int{{0, 1}, {1, 2}, {0, 2}} {
		notPSD[ij[0]][ij[1]], notPSD[ij[1]][ij[0]] = -0.9, -0.9
	}
	for i, m := range [][][]float64{asym, diag, notPSD} {
		_, err := ManningLossPropagate(x, sd, m)
		var ce *InvalidCorrelationError
		if !errors.As(err, &ce) {
			t.Fatalf("matrix %d: %v", i, err)
		}
	}
	_, err := ManningLossPropagate([]float64{0.1, -1, 0.3, 0.01}, sd, nil)
	var ie *InvalidInputError
	if !errors.As(err, &ie) {
		t.Fatalf("plain error: %v", err)
	}
	_, err = HazenWilliamsResistanceU(mex(500), mex(0.15), mex(-1))
	if !errors.As(err, &ie) {
		t.Fatalf("resistance plain error: %v", err)
	}
}

// Scenario Complete Rust parity: warnings and unavailable outputs of tests/uncertain.rs.
func TestUncertainRustParityWarningsAndUnavailable(t *testing.T) {
	x := []float64{0.07, 120, 0.35, 0.013}
	p, err := ManningLossPropagate(x, []float64{0, 0, 0.2, 0}, nil)
	if err != nil || p[0].Warning == nil || *p[0].Warning != (Warning{Kind: "near_limit", Input: "diameter"}) {
		t.Fatalf("diameter warning: %v %v", p[0].Warning, err)
	}
	p, err = ManningLossPropagate(x, []float64{0.001, 0, 0, 0}, nil)
	if err != nil || p[0].Warning != nil {
		t.Fatalf("no warning expected: %v %v", p[0].Warning, err)
	}
	p, err = ManningLossPropagate([]float64{0.005, 100, 0.3, 0.012}, []float64{0.01, 0, 0, 0}, nil)
	if err != nil || !p[0].Available() || p[0].Warning == nil || p[0].Warning.Input != "q" || p[0].StdDev <= 0 {
		t.Fatalf("zero flow head: %v %v", p[0], err)
	}
	var ue *UnavailableError
	if p[1].Available() || !errors.As(p[1].Err, &ue) || ue.Input != "q" || !math.IsNaN(p[1].StdDev) {
		t.Fatalf("zero flow slope: %v", p[1])
	}
	h, err := HazenWilliamsLossU(Measured[float64]{0, 0.01}, mex(10), mex(0.1), mex(100))
	if err != nil || h[0].Err != nil || h[1].Err == nil {
		t.Fatalf("hw loss: %v %v", h, err)
	}
	if h[0].String() == "" || !strings.Contains(h[1].String(), "unavailable") {
		t.Fatalf("display: %v", h)
	}
}

// Scenario Complete Rust parity: every in-scope function that has a Go uncertain form is called
// with exact inputs; the value has the plain bits and the std_dev is 0.
func TestUncertainEveryGoFormHasPlainValue(t *testing.T) {
	q, l, d, c := 0.04, 90.0, 0.25, 120.0
	rhw, err := HazenWilliamsLossRhw(q, l, d, c)
	if err != nil {
		t.Fatal(err)
	}
	pr, err := HazenWilliamsLossRhwPropagate([]float64{q, l, d, c}, make([]float64, 4), nil)
	if err != nil || pr[0].Value != rhw[0] || pr[1].Value != rhw[1] || pr[0].StdDev != 0 {
		t.Fatalf("rhw %v %v", pr, err)
	}
	ml, err := MinorLoss(q, d, 2)
	if err != nil {
		t.Fatal(err)
	}
	pm, err := MinorLossPropagate([]float64{q, d, 2}, make([]float64, 3), nil)
	if err != nil || pm[0].Value != ml[0] || pm[1].Value != ml[1] || len(pm[0].Gradient) != 3 {
		t.Fatalf("minor %v %v", pm, err)
	}
	hr, err := HazenWilliamsResistance(l, d, c)
	if err != nil {
		t.Fatal(err)
	}
	ph, err := HazenWilliamsResistancePropagate([]float64{l, d, c}, make([]float64, 3), nil)
	if err != nil || ph.Value != hr || len(ph.Gradient) != 3 {
		t.Fatalf("resistance %v %v", ph, err)
	}
}

// Scenario Go usage documentation: the plain example comes first and has no uncertainty words;
// the later section shows the plain and the U call and says that plain calls do not change.
func TestDocsGoUncertaintySection(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	plain := strings.Index(doc, "## Example")
	section := strings.Index(doc, "## Uncertainty")
	if plain < 0 || section < plain {
		t.Fatalf("example at %d, uncertainty section at %d", plain, section)
	}
	for _, word := range []string{"uncertain", "std_dev", "stddev", "measured"} {
		if strings.Contains(strings.ToLower(doc[:section]), word) {
			t.Fatalf("the part before the uncertainty section uses %q", word)
		}
	}
	tail := doc[section:]
	for _, want := range []string{"fluidnetwork.MinorLoss(", "fluidnetwork.MinorLossU(", "The plain calls do not change"} {
		if !strings.Contains(tail, want) {
			t.Fatalf("the uncertainty section has no %q", want)
		}
	}
	plainCall, err := MinorLoss(0.05, 0.3, 1.5)
	if err != nil {
		t.Fatal(err)
	}
	u, err := MinorLossU(mex(0.05), mex(0.3), mex(1.5))
	if err != nil || plainCall[0] != u[0].Value || u[0].StdDev != 0 {
		t.Fatalf("documented calls differ: %v %v %v", plainCall, u, err)
	}
}
