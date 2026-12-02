package fluidnetwork

import (
	"errors"
	"math"
	"testing"
)

func emitter[T Float](a []T) ([2]T, error) { return EmitterFlow(a[1], a[2], a[3]) }

func demand[T Float](a []T) ([2]T, error) { return PressureDemand(a[1], a[2], a[3], a[4], a[5]) }

func counts(r report) [3]int { return [3]int{r.rows, r.errorRows, r.xRows} }

func TestEmitterFlowReplaysF64(t *testing.T) {
	if c := counts(replayEntry(t, "emitter_flow", emitter[float64])); c != [3]int{111, 3, 54} {
		t.Fatalf("counts %v", c)
	}
}

func TestEmitterFlowReplaysF32(t *testing.T) {
	if c := counts(replayEntry(t, "emitter_flow", emitter[float32])); c != [3]int{111, 3, 54} {
		t.Fatalf("counts %v", c)
	}
}

func TestPressureDemandReplaysF64(t *testing.T) {
	if c := counts(replayEntry(t, "pressure_demand", demand[float64])); c != [3]int{149, 5, 72} {
		t.Fatalf("counts %v", c)
	}
}

func TestPressureDemandReplaysF32(t *testing.T) {
	if c := counts(replayEntry(t, "pressure_demand", demand[float32])); c != [3]int{149, 5, 72} {
		t.Fatalf("counts %v", c)
	}
}

func rel(a, b float64) float64 {
	return math.Abs(a-b) / max(math.Abs(a), math.Abs(b), math.SmallestNonzeroFloat64)
}

func up(x float64) float64   { return math.Nextafter(x, math.Inf(1)) }
func down(x float64) float64 { return math.Nextafter(x, math.Inf(-1)) }
func ulp(v float64) float64  { return math.Abs(up(v) - v) }

func val(v [2]float64, err error) [2]float64 {
	if err != nil {
		panic(err)
	}
	return v
}

func TestPressureDemandRisesWithPressureAndStaysInRange(t *testing.T) {
	const required, pMin, pRequired = 1.0, 2.0, 10.0
	start, spacing, slack := pMin-1, (pRequired+1-(pMin-1))/39, 4*ulp(required)
	for _, exponent := range []float64{0.5, 1, 2} {
		prev := math.NaN()
		for i := range 40 {
			p := start + float64(i)*spacing
			q := val(PressureDemand(required, pMin, pRequired, p, exponent))[0]
			if q < 0 || q > required+slack || (i > 0 && q+slack < prev) || (i == 0 && q != 0) || (i == 39 && q != required) {
				t.Fatalf("%v %v %v after %v", exponent, p, q, prev)
			}
			prev = q
		}
	}
}

func TestPressureDemandIsContinuousAtBothLimits(t *testing.T) {
	if up(1) != math.Float64frombits(math.Float64bits(1)+1) || down(1) != math.Float64frombits(math.Float64bits(1)-1) {
		t.Fatal("neighbours")
	}
	for _, band := range [][2]float64{{0, 10}, {2, 18}, {-2, 6}} {
		for _, exponent := range []float64{1, 2} {
			limit := 4 * ulp(1)
			for _, p := range band {
				q := val(PressureDemand(1, band[0], band[1], p, exponent))[0]
				for _, n := range []float64{down(p), up(p)} {
					qn := val(PressureDemand(1, band[0], band[1], n, exponent))[0]
					if math.Abs(q-qn) > limit {
						t.Fatalf("%v %v %v %v %v", exponent, p, n, q, qn)
					}
				}
			}
		}
	}
}

func TestEmitterFlowAndSlopeAreZeroAtAndBelowZero(t *testing.T) {
	for _, p := range []float64{-40, -1, -1e-20, math.Copysign(0, -1), 0} {
		for _, exponent := range []float64{0.5, 1, 2} {
			if v := val(EmitterFlow(0.03, exponent, p)); v != [2]float64{} {
				t.Fatalf("%v %v %v", p, exponent, v)
			}
		}
	}
}

func TestEmitterFlowAndPressureDemandSlopeMatchesACentralDifference(t *testing.T) {
	for _, p := range []float64{0.2, 0.8, 1.5, 4, 12} {
		h := 1e-6 * p
		slope := val(EmitterFlow(0.04, 1.5, p))[1]
		above, below := val(EmitterFlow(0.04, 1.5, p+h))[0], val(EmitterFlow(0.04, 1.5, p-h))[0]
		if d := (above - below) / (2 * h); rel(slope, d) >= 1e-6 {
			t.Fatalf("%v %v %v", p, slope, d)
		}
	}
	for i := 1; i <= 5; i++ {
		p := 1 + (9-1.0)*float64(i)/6
		h := 1e-6 * p
		slope := val(PressureDemand(0.25, 1, 9, p, 1.5))[1]
		above, below := val(PressureDemand(0.25, 1, 9, p+h, 1.5))[0], val(PressureDemand(0.25, 1, 9, p-h, 1.5))[0]
		if d := (above - below) / (2 * h); rel(slope, d) >= 1e-6 {
			t.Fatalf("%v %v %v", p, slope, d)
		}
	}
}

func TestEmitterFlowAndPressureDemandF32AgreesWithF64(t *testing.T) {
	agree := func(a [2]float64, b [2]float32, err error) {
		t.Helper()
		if err != nil || rel(float64(b[0]), a[0]) >= 1e-5 || rel(float64(b[1]), a[1]) >= 1e-5 {
			t.Fatalf("%v %v %v", a, b, err)
		}
	}
	for _, c := range [][3]float64{{0.25, 0.5, 0}, {0.25, 0.5, 0.25}, {0.5, 1, 2}, {0.25, 2, 4}, {0.5, 1.5, 1}} {
		b, err := EmitterFlow(float32(c[0]), float32(c[1]), float32(c[2]))
		agree(val(EmitterFlow(c[0], c[1], c[2])), b, err)
	}
	for _, c := range [][5]float64{{0.25, 0, 8, -1, 0.5}, {0.25, 0, 8, 0, 2}, {0.25, 0, 8, 2, 0.5}, {0.5, -2, 6, 2, 1}, {0.25, 0, 4, 4, 2}, {0.25, 0, 4, 8, 1.5}} {
		b, err := PressureDemand(float32(c[0]), float32(c[1]), float32(c[2]), float32(c[3]), float32(c[4]))
		agree(val(PressureDemand(c[0], c[1], c[2], c[3], c[4])), b, err)
	}
}

func invalidName(err error) string {
	var in *InvalidInputError
	if errors.As(err, &in) {
		return in.Name
	}
	return "none"
}

func TestEmitterFlowErrorsNameTheArgument(t *testing.T) {
	inf, nan := math.Inf(1), math.NaN()
	for _, c := range []struct {
		name    string
		a, b, p float64
	}{
		{"coefficient", -1, 0.5, 1},
		{"coefficient", inf, 1, 1},
		{"exponent", 1, 0, 1},
		{"exponent", 1, nan, 1},
		{"pressure", 1, 0.5, nan},
		{"coefficient", -1, -2, nan},
	} {
		if _, err := EmitterFlow(c.a, c.b, c.p); invalidName(err) != c.name {
			t.Fatalf("%v: %v", c, err)
		}
	}
	if v := val(EmitterFlow(0.0, 1, 3)); v != [2]float64{} {
		t.Fatal(v)
	}
	if _, err := EmitterFlow(1e200, 2, 1e200); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	if _, err := EmitterFlow(float32(1e20), 2, 1e20); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}

func TestPressureDemandErrorsNameTheArgument(t *testing.T) {
	inf, nan := math.Inf(1), math.NaN()
	for _, c := range []struct {
		name string
		a    [5]float64
	}{
		{"required", [5]float64{-0.1, 0, 10, 5, 0.5}},
		{"p_min", [5]float64{0.1, nan, 10, 5, 0.5}},
		{"p_required", [5]float64{0.1, 5, 5, 5, 0.5}},
		{"p_required", [5]float64{0.1, 6, 5, 5, 0.5}},
		{"p_required", [5]float64{0.1, 0, inf, 5, 0.5}},
		{"pressure", [5]float64{0.1, 0, 10, inf, 0.5}},
		{"exponent", [5]float64{0.1, 0, 10, 5, 0}},
		{"required", [5]float64{-1, nan, 1, nan, 0}},
	} {
		if _, err := PressureDemand(c.a[0], c.a[1], c.a[2], c.a[3], c.a[4]); invalidName(err) != c.name {
			t.Fatalf("%v: %v", c, err)
		}
	}
	if v := val(PressureDemand(0.0, 0, 1, 0.25, 2)); v != [2]float64{} {
		t.Fatal(v)
	}
	if _, err := PressureDemand(1e300, 0, 1, 1e-300, 0.5); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}
