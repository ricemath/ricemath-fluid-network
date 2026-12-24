package fluidnetwork

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func testLaw(x, sd []float64) law[float64] {
	return law[float64]{
		x: x, sd: sd, names: []string{"q", "k"},
		lo: []float64{noLimit, 0}, exps: []float64{2, 1},
	}
}

// Scenario Correlated propagation.
func TestUncertainCorrelatedPropagation(t *testing.T) {
	s := []spec{{name: "a", x: 1, u: 0.1}, {name: "b", x: 1, u: 0.2}, {name: "c", x: 1, u: 0}}
	g := []float64{1, 2, 5}
	id, err := makeCorr[float64](nil, 3)
	if err != nil {
		t.Fatal(err)
	}
	want := 0.1*0.1 + 0.4*0.4
	if got := variance(g, s, id); math.Abs(got-want) > 1e-15 {
		t.Fatalf("identity variance %v want %v", got, want)
	}
	c := [][]float64{{1, 0.5, 0}, {0.5, 1, 0}, {0, 0, 1}}
	r, err := makeCorr(c, 3)
	if err != nil {
		t.Fatal(err)
	}
	want += 2 * 0.5 * 0.1 * 0.4
	if got := variance(g, s, r); math.Abs(got-want) > 1e-15 {
		t.Fatalf("correlated variance %v want %v", got, want)
	}
	for _, bad := range [][][]float64{
		{{1, 0.5, 0}, {0.4, 1, 0}, {0, 0, 1}},
		{{2, 0, 0}, {0, 1, 0}, {0, 0, 1}},
		{{1, 1, -1}, {1, 1, 1}, {-1, 1, 1}},
		{{1, 0}, {0, 1}},
	} {
		_, err := makeCorr(bad, 3)
		var ce *InvalidCorrelationError
		if !errors.As(err, &ce) {
			t.Fatalf("want InvalidCorrelationError, got %v", err)
		}
	}
}

// Scenario Invalid standard deviations.
func TestUncertainInvalidStdDev(t *testing.T) {
	for _, sd := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := makeSpecs([]string{"q", "k"}, []float64{1, 1}, []float64{0.1, sd}, []float64{noLimit, 0})
		var se *InvalidStdDevError
		if !errors.As(err, &se) || se.Name != "k" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("sd %v: got %v", sd, err)
		}
		if _, err := NewMeasured(1.0, sd); !errors.As(err, &se) {
			t.Fatalf("NewMeasured sd %v: got %v", sd, err)
		}
	}
	if m := ExactMeasured(2.0); m.StdDev != 0 || m.Value != 2 {
		t.Fatal("exact")
	}
}

// Scenario Range boundaries.
func TestUncertainRangeBoundaries(t *testing.T) {
	p, err := powerSingle(4.0, testLaw([]float64{1, 0.1}, []float64{0, 0.06}))
	if err != nil {
		t.Fatal(err)
	}
	if p.Warning == nil || p.Warning.Kind != "near_limit" || p.Warning.Input != "k" {
		t.Fatalf("warning %v", p.Warning)
	}
	if !strings.Contains(p.String(), "near_limit: k") {
		t.Fatalf("string %q", p.String())
	}
	_, err = powerSingle(4.0, testLaw([]float64{1, -0.1}, []float64{0, 0.06}))
	var ie *InvalidInputError
	if !errors.As(err, &ie) || !errors.Is(err, ErrInvalidInput) || ie.Name != "k" {
		t.Fatalf("want plain range error, got %v", err)
	}
	if q := p.Uncertain(); q.Warning != p.Warning || q.StdDev != p.StdDev {
		t.Fatal("Uncertain drops more than the gradient")
	}
}

// Scenario Correlated corners.
func TestUncertainCorners(t *testing.T) {
	s := []spec{{name: "q", x: 0, u: 1, lo: noLimit}, {name: "k", x: 2, u: 0.5, lo: 0}}
	r, cerr := makeCorr[float64](nil, 2)
	if cerr != nil {
		t.Fatal(cerr)
	}
	sides := [][]float64{{1, 2}, {3, 1}}
	u := math.Sqrt(math.Max(variance(sides[0], s, r), variance(sides[1], s, r)))
	step := 0.005 * u
	p := combine(7.0, s, r, sides, step, "q", false)
	if p.Err != nil || p.Warning == nil || p.Warning.Input != "q" {
		t.Fatalf("corner %v", p)
	}
	std := u + step
	if math.Abs(p.StdDev-std) > 1e-15 {
		t.Fatalf("std %v want %v", p.StdDev, std)
	}
	if math.Abs(p.Gradient[0]-3*std/u) > 1e-15 || math.Abs(p.Gradient[1]-std/u) > 1e-15 {
		t.Fatalf("gradient %v", p.Gradient)
	}
	zero := []spec{{name: "q", x: 0, u: 1, lo: noLimit}}
	z := combine(7.0, zero, [][]float64{{1}}, [][]float64{{0}, {0}}, 0, "q", false)
	if z.Err != nil || z.StdDev != 0 || z.Gradient[0] != 0 {
		t.Fatalf("zero deviation %v", z)
	}
}

	r, cerr := makeCorr[float64](nil, 1)
	if cerr != nil {
		t.Fatal(cerr)
	}
func TestUncertainJumpAvailability(t *testing.T) {
	s := []spec{{name: "q", x: 0, u: 1, lo: noLimit}}
	r, _ := makeCorr[float64](nil, 1)
	jump := combine(7.0, s, r, [][]float64{{1}, {-1}}, 0.5, "q", false)
	var ue *UnavailableError
	if !errors.As(jump.Err, &ue) || !math.IsNaN(jump.Value) || !math.IsNaN(jump.StdDev) || jump.Available() {
		t.Fatalf("jump %v", jump)
	}
	ok := combine(7.0, s, r, [][]float64{{1}}, 0, "q", false)
	if _, err := pairOutputs(jump, ok); err != nil {
		t.Fatalf("one output remains: %v", err)
	}
	_, err := pairOutputs(jump, jump)
	var ne *NoOutputError
	if !errors.As(err, &ne) {
		t.Fatalf("want NoOutputError, got %v", err)
	}
	if _, err = singleOutput(jump); !errors.As(err, &ne) {
		t.Fatalf("single: %v", err)
	}
	// Near q = 0 the power law gives h with a corner and no slope output.
	pp, err := powerPair([2]float64{1, 2}, testLaw([]float64{0.5, 1}, []float64{1, 0.1}))
	if err != nil || !pp[0].Available() || pp[1].Available() {
		t.Fatalf("power pair %v %v", pp, err)
	}
}

// Scenario Propagation gate: the exact input contributes zero and the plain path is unchanged.
func TestUncertainExactInputsAndPlainPath(t *testing.T) {
	p, err := powerSingle(8.0, testLaw([]float64{2, 2}, []float64{0, 0}))
	if err != nil || p.StdDev != 0 || len(p.Gradient) != 2 || p.Gradient[0] != 8 {
		t.Fatalf("exact %v %v", p, err)
	}
	if ms := ExactMeasured(float32(1)); ms.StdDev != 0 {
		t.Fatal("float32 exact")
	}
}
