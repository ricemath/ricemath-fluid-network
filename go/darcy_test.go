package fluidnetwork

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-network-rust/go/internal/fixture"
)

func hydraulicReplays[T Float](t *testing.T) {
	t.Helper()
	laws := map[string]func([]T) (T, error){
		"reynolds":                  func(a []T) (T, error) { return Reynolds(a[0], a[1], a[2]) },
		"darcy_friction_factor":     func(a []T) (T, error) { return DarcyFrictionFactor(a[0], a[1]) },
		"darcy_weisbach_loss":       func(a []T) (T, error) { v, e := DarcyWeisbachLoss(a[1], a[2], a[3], a[4], a[5]); return at(v, a[0]), e },
		"colebrook_friction_factor": func(a []T) (T, error) { v, e := ColebrookFrictionFactor(a[1], a[2]); return at(v, a[0]), e },
		"churchill_friction_factor": func(a []T) (T, error) { return ChurchillFrictionFactor(a[0], a[1]) },
		"haaland_friction_factor":   func(a []T) (T, error) { return HaalandFrictionFactor(a[0], a[1]) },
		"hazen_williams_resistance": func(a []T) (T, error) { return HazenWilliamsResistance(a[0], a[1], a[2]) },
		"hazen_williams_loss":       func(a []T) (T, error) { v, e := HazenWilliamsLoss(a[1], a[2], a[3], a[4]); return at(v, a[0]), e },
		"gga_solve":                 replayGga[T],
	}
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	for i, base := range []string{"fixtures/values", "data/colebrook", "data/friction_explicit"} {
		table, err := fixture.Read("../tests/" + base + suffix)
		if err != nil {
			t.Fatal(err)
		}
		s := tally{last: map[string][2]float64{}, eps: float64(epsilon[T]()), tiny: float64(minPositive[T]())}
		for _, f := range table.Rows {
			law, ok := laws[f[0]]
			if !ok {
				continue
			}
			a := []T{}
			for _, v := range strings.Split(f[1], ",") {
				a = append(a, T(num(v)))
			}
			r := row{function: f[0], mono: f[7], group: f[8]}
			if f[2] != "-" {
				r.errText = f[2]
			} else {
				r.o, r.scale, r.k = num(f[3]), num(f[4]), num(f[5])
			}
			if f[6] != "-" {
				r.x, r.hasX = num(f[6]), true
			}
			v, e := law(a)
			s.check(r, f[0]+" "+f[1], float64(v), e)
		}
		if s.rows != []int{417, 24, 40}[i] || len(s.failures) > 0 {
			t.Fatalf("%s: %+v %v", base, s.report, s.failures)
		}
		t.Logf("%s%s: %+v", base, suffix, s.report)
	}
}

func TestReynoldsErrors(t *testing.T) {
	for i, name := range []string{"q", "diameter", "viscosity"} {
		a := [3]float64{1, 1, 1}
		a[i] = math.NaN()
		_, e := Reynolds(a[0], a[1], a[2])
		modelError(t, e, name, "")
	}
}
