package fluidnetwork

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func pumpTankOK(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func pumpTankClose[T Float](t *testing.T, got, want, bound T) {
	t.Helper()
	if !isFinite(got) || abs(got-want) > bound {
		t.Fatalf("got %v, want %v, bound %v", got, want, bound)
	}
}

func TestPumpCurveThreePointsPassesThroughPoints(t *testing.T) {
	for _, points := range [][3][2]float64{
		{{0, 50}, {.05, 40}, {.1, 10}},
		{{0, 100}, {.02, 95}, {.04, 60}},
		{{0, 30}, {.1, 20}, {.10001, 19.999}},
		{{0, 8}, {.001, 7.5}, {.003, 0}},
		{{0, 60}, {.01, 30}, {.05, 20}},
	} {
		c, err := PumpCurveThreePoints(points)
		pumpTankOK(t, err)
		for _, p := range points {
			pumpTankClose(t, c[0]-c[1]*powf(p[0], c[2]), p[1], 1e-12*c[0])
		}
	}
	for _, p := range [][2]float64{{1e-4, .5}, {.01, 30}, {.05, 120}, {2, .5}, {1, 3}} {
		c, err := PumpCurveOnePoint(p[0], p[1])
		pumpTankOK(t, err)
		for _, qh := range [][2]float64{{0, c[0]}, {p[0], p[1]}, {2 * p[0], 0}} {
			pumpTankClose(t, c[0]-c[1]*powf(qh[0], c[2]), qh[1], 1e-12*c[0])
		}
	}
}

func TestPumpGainFallsWithFlow(t *testing.T) {
	for _, p := range [][5]float64{{40, 4000, 2, 1, .005}, {60, 1500, 1.5, .6, .004}} {
		previous := math.MaxFloat64
		for i := 0; i < 20; i++ {
			v, err := PumpGain([3]float64{p[0], p[1], p[2]}, p[3], float64(i)*p[4])
			pumpTankOK(t, err)
			if v[0] >= previous || v[1] > 0 {
				t.Fatal("gain must fall", v, previous)
			}
			previous = v[0]
		}
	}
}

func TestPumpGainSpeedOneIsCurve(t *testing.T) {
	for _, c := range [][3]float64{{40, 4000, 2}, {60, 1500, 1.5}, {30, 25, 1}, {20, 12, 2.5}} {
		for _, q := range []float64{0, 1e-6, 1e-4, .01, .02, .05} {
			v, err := PumpGain(c, 1, q)
			pumpTankOK(t, err)
			for i, want := range [2]float64{c[0] - c[1]*powf(q, c[2]), -(c[2] * c[1] * powf(q, c[2]-1))} {
				a, b := math.Float64bits(v[i]), math.Float64bits(want)
				if a > b {
					a, b = b, a
				}
				if b-a > 4 {
					t.Fatal("speed one ulps", v[i], want, b-a)
				}
			}
		}
	}
}

func TestPumpGainSlopeAtZeroFlow(t *testing.T) {
	for _, c := range [][3]float64{{40, 4000, 2}, {60, 1500, 1.5}, {8, 3, 3}, {12, 0, 1.5}} {
		for _, s := range []float64{.6, 1, 1.25, 2} {
			v, err := PumpGain(c, s, 0)
			pumpTankOK(t, err)
			if v[1] != 0 {
				t.Fatal(v)
			}
		}
	}
	for _, s := range []float64{.6, 1} {
		_, err := PumpGain([3]float64{20, 12, .8}, s, 0)
		if !errors.Is(err, ErrNoValue) {
			t.Fatal(err)
		}
	}
}

func TestPumpCurveThreePointsCloseFlowsKeepExponent(t *testing.T) {
	c, err := PumpCurveThreePoints([3][2]float64{{0, 30}, {.1, 20}, {.10001, 19.999}})
	pumpTankOK(t, err)
	for _, r := range rows[float64]() {
		if r.function == "pump_curve_three_points" && r.errText == "" && r.args[0] == 2 && r.args[5] == .10001 {
			pumpTankClose(t, c[2], r.o, 1e-9*math.Abs(r.o))
			return
		}
	}
	t.Fatal("missing exponent oracle")
}

func TestPumpFlowAtHeadInverseProperties(t *testing.T) {
	pumpInverseProperties[float64](t)
	pumpInverseProperties[float32](t)
}

func pumpInverseProperties[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []float64{.8, 2, 3} {
		for _, s := range []float64{.8, 1} {
			curve := [3]T{40, T(40 / math.Pow(.1, c)), T(c)}
			previous := T(1)
			for _, fraction := range []float64{0, .5, .9} {
				h := T(40 * s * s * fraction)
				v, err := PumpFlowAtHead(curve, T(s), h)
				pumpTankOK(t, err)
				g, err := PumpGain(curve, T(s), v[0])
				pumpTankOK(t, err)
				scale := max(T(s*s*40)+h, 1)
				pumpTankClose(t, g[0], h, 4*epsilon[T]()*scale)
				pumpTankClose(t, v[1]*g[1], 1, 64*epsilon[T]()*scale/(T(s*s*40)-h))
				if v[0] >= previous {
					t.Fatal("inverse must decrease", v)
				}
				previous = v[0]
			}
		}
	}
}

func TestPumpCurveOnePointInputErrors(t *testing.T) {
	for _, p := range [][2]float64{{0, 10}, {-1, 10}, {math.Inf(1), 1}, {math.NaN(), 0}, {.1, math.NaN()}, {.1, 0}, {.1, math.Inf(-1)}} {
		_, err := PumpCurveOnePoint(p[0], p[1])
		name := "head"
		if !isFinite(p[0]) || p[0] <= 0 {
			name = "flow"
		}
		var in *InvalidInputError
		if !errors.As(err, &in) || in.Name != name {
			t.Fatal(p, err, name)
		}
	}
}

func TestPumpCurveThreePointsInputErrors(t *testing.T) {
	for _, p := range [][3][2]float64{
		{{.1, 50}, {.05, 40}, {.1, 10}},
		{{0, 50}, {.1, 40}, {.05, 10}},
		{{0, 50}, {.05, 60}, {.1, 10}},
		{{0, 10}, {.1, 10}, {.2, 0}},
		{{0, 10}, {.1, 5}, {.2, -1}},
		{{math.NaN(), 1}, {.1, .5}, {.2, 0}},
		{{0, math.Inf(1)}, {.1, .5}, {.2, 0}},
		{{0, 4}, {0, 3}, {1, 1}},
	} {
		_, err := PumpCurveThreePoints(p)
		if !errorMatches("InvalidInput:points", err) {
			t.Fatal(p, err)
		}
	}
}

func TestPumpGainInputErrors(t *testing.T) {
	for _, c := range [][3]float64{{0, 1, 2}, {-1, 1, 2}, {10, -1, 2}, {10, math.NaN(), 2}, {10, 1, 0}, {10, 1, math.Inf(1)}} {
		_, err := PumpGain(c, 0, -1)
		if !errorMatches("InvalidInput:curve", err) {
			t.Fatal(c, err)
		}
	}
	for _, p := range [][2]float64{{0, .1}, {math.NaN(), .1}, {1, -.1}, {1, math.NaN()}, {-2, -1}} {
		name := "q"
		if !isFinite(p[0]) || p[0] <= 0 {
			name = "speed"
		}
		_, err := PumpGain([3]float64{10, 1, 2}, p[0], p[1])
		if !errorMatches("InvalidInput:"+name, err) {
			t.Fatal(p, err)
		}
	}
}

func TestPumpCurveOnePointReplays(t *testing.T) { pumpReplays[float64](t); pumpReplays[float32](t) }

func pumpReplays[T Float](t *testing.T) {
	t.Helper()
	one := replay(t, "pump_curve_one_point", func(a []T) (T, error) {
		v, err := PumpCurveOnePoint(a[1], a[2])
		return v[intOf(a[0])], err
	})
	three := replay(t, "pump_curve_three_points", func(a []T) (T, error) {
		v, err := PumpCurveThreePoints([3][2]T{{a[1], a[2]}, {a[3], a[4]}, {a[5], a[6]}})
		return v[intOf(a[0])], err
	})
	gain := replay(t, "pump_gain", func(a []T) (T, error) {
		v, err := PumpGain([3]T{a[1], a[2], a[3]}, a[4], a[5])
		return at(v, a[0]), err
	})
	if one.rows != 38 || one.errorRows != 2 || three.rows != 18 || three.errorRows != 3 || gain.rows != 97 || gain.errorRows != 7 || gain.xRows != 45 {
		t.Fatal("pump replay counts", one, three, gain)
	}
}

// extraReplay uses the shared O/X/P checker for generated tables under tests/data.
func extraReplay[T Float](t *testing.T, name string, count, errors int, f func(string, []T) (T, error)) {
	t.Helper()
	if is32[T]() {
		name += "_f32"
	}
	data, err := os.ReadFile(filepath.Clean(filepath.Join("..", "tests", "data", name+".tsv")))
	if err != nil {
		t.Fatal(err)
	}
	tiny := math.Ldexp(1, -1022)
	if is32[T]() {
		tiny = math.Ldexp(1, -126)
	}
	s := &tally{eps: float64(epsilon[T]()), tiny: tiny, last: map[string][2]float64{}}
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		c := strings.Split(line, "\t")
		r := row{function: c[0], mono: c[7], group: c[8]}
		parts := strings.Split(c[1], ",")
		a := make([]T, len(parts))
		for i, p := range parts {
			a[i] = T(num(p))
		}
		if c[2] != "-" {
			r.errText = c[2]
			if c[2] != "NoValue" && !strings.HasPrefix(c[2], "InvalidInput:") {
				r.errText = "InvalidInput:" + c[2]
			}
		} else {
			r.o, r.scale, r.k = num(c[3]), num(c[4]), num(c[5])
		}
		if c[6] != "-" {
			r.x, r.hasX = num(c[6]), true
		}
		got, callErr := f(c[0], a)
		s.check(r, name+": "+line, float64(got), callErr)
	}
	if s.rows != count || s.errorRows != errors {
		t.Errorf("%s counts: %+v", name, s.report)
	}
	if len(s.failures) != 0 {
		t.Errorf("%s", strings.Join(s.failures, "\n"))
	}
	t.Logf("%s: %+v", name, s.report)
}

func TestPumpFlowAtHeadReplays(t *testing.T) {
	pumpInverseReplay[float64](t)
	pumpInverseReplay[float32](t)
}

func pumpInverseReplay[T Float](t *testing.T) {
	t.Helper()
	extraReplay(t, "pump_inverse", 42, 6, func(_ string, a []T) (T, error) {
		v, err := PumpFlowAtHead([3]T{a[1], a[2], a[3]}, a[4], a[5])
		return at(v, a[0]), err
	})
}
