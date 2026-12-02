package fluidnetwork

import (
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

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
	data, err := os.ReadFile(filepath.Join("..", "tests", "data", name+".tsv"))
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
