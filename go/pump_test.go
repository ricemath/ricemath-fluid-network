package fluidnetwork

import (
	"math"
	"path/filepath"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-network-rust/go/internal/fixture"
)

func TestPumpCurveOnePointPumpCurveThreePointsPumpGainPumpFlowAtHeadReplays(t *testing.T) {
	pumpReplays[float64](t)
	pumpReplays[float32](t)
}

func pumpReplays[T Float](t *testing.T) {
	t.Helper()
	calls := map[string]func([]T) (T, error){
		"pump_curve_one_point": func(a []T) (T, error) { v, e := PumpCurveOnePoint(a[1], a[2]); return v[intOf(a[0])], e },
		"pump_curve_three_points": func(a []T) (T, error) {
			v, e := PumpCurveThreePoints([3][2]T{{a[1], a[2]}, {a[3], a[4]}, {a[5], a[6]}})
			return v[intOf(a[0])], e
		},
		"pump_gain": func(a []T) (T, error) { v, e := PumpGain([3]T{a[1], a[2], a[3]}, a[4], a[5]); return at(v, a[0]), e },
	}
	for name, f := range calls {
		replay(t, name, f)
	}
	extraReplay(t, "pump_inverse", 41, 6, func(_ string, a []T) (T, error) {
		v, e := PumpFlowAtHead([3]T{a[1], a[2], a[3]}, a[4], a[5])
		return at(v, a[0]), e
	})
}

func TestPumpCurveOnePointInputErrors(t *testing.T) {
	for _, p := range [][2]float64{{0, 10}, {-1, 10}, {math.Inf(1), 1}, {math.NaN(), 0}, {.1, math.NaN()}, {.1, 0}, {.1, math.Inf(-1)}} {
		_, err := PumpCurveOnePoint(p[0], p[1])
		name := "head"
		if !isFinite(p[0]) || p[0] <= 0 {
			name = "flow"
		}
		if invalidName(err) != name {
			t.Fatal(p, err, name)
		}
	}
}

// extraReplay uses the shared O/X/P checker for generated tables under tests/data.
func extraReplay[T Float](t *testing.T, name string, count, errors int, f func(string, []T) (T, error)) {
	t.Helper()
	if is32[T]() {
		name += "_f32"
	}
	table, err := fixture.Read(filepath.Join("..", "tests", "data", name+".tsv"))
	if err != nil {
		t.Fatal(err)
	}
	tiny := math.Ldexp(1, -1022)
	if is32[T]() {
		tiny = math.Ldexp(1, -126)
	}
	s := &tally{eps: float64(epsilon[T]()), tiny: tiny, last: map[string][2]float64{}}
	for _, c := range table.Rows {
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
		s.check(r, name+": "+c[0]+"("+c[1]+")", float64(got), callErr)
	}
	if s.rows != count || s.errorRows != errors {
		t.Errorf("%s counts: %+v", name, s.report)
	}
	if len(s.failures) != 0 {
		t.Errorf("%s", strings.Join(s.failures, "\n"))
	}
	t.Logf("%s: %+v", name, s.report)
}
