package fluidnetwork

import (
	"errors"
	"math"
	"path/filepath"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-network-rust/go/internal/fixture"
)

func darcyReplays[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name  string
		f     func([]T) (T, error)
		count int
	}{
		{"reynolds", func(a []T) (T, error) { return Reynolds(a[0], a[1], a[2]) }, 56},
		{"darcy_friction_factor", func(a []T) (T, error) { return DarcyFrictionFactor(a[0], a[1]) }, 92},
		{"darcy_weisbach_loss", func(a []T) (T, error) { v, e := DarcyWeisbachLoss(a[1], a[2], a[3], a[4], a[5]); return at(v, a[0]), e }, 71},
	} {
		if got := replay(t, c.name, c.f).rows; got != c.count {
			t.Fatalf("%s counts %v", c.name, got)
		}
	}
}

func TestReynoldsDarcyFrictionFactorDarcyWeisbachLossReplays(t *testing.T) {
	darcyReplays[float64](t)
	darcyReplays[float32](t)
}

func explicitLaw[T Float](name string, re, rough T) (T, error) {
	if name == "churchill_friction_factor" {
		return ChurchillFrictionFactor(re, rough)
	}
	return HaalandFrictionFactor(re, rough)
}

func extraFrictionReplays[T Float](t *testing.T, base string, want [2]int) {
	t.Helper()
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	name := base + suffix
	table, err := fixture.Read(filepath.Join("..", "tests", "data", name))
	if err != nil {
		t.Fatal(err)
	}
	if strings.Join(table.Columns, "\t") != "function\targs\terror\to\tscale\tk\tx\tmono\tgroup" {
		t.Fatal("columns")
	}
	s := tally{last: make(map[string][2]float64), eps: float64(epsilon[T]()), tiny: float64(minPositive[T]())}
	for _, f := range table.Rows {
		a, err := fixture.Floats(f[1], ",")
		if err != nil {
			t.Fatal(err)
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
		var y T
		var e error
		if base == "colebrook" {
			v, er := ColebrookFrictionFactor(T(a[1]), T(a[2]))
			y, e = at(v, T(a[0])), er
		} else {
			y, e = explicitLaw(f[0], T(a[0]), T(a[1]))
		}
		s.check(r, name+" "+f[1], float64(y), e)
	}
	if len(s.failures) > 0 {
		t.Error(strings.Join(s.failures, "\n"))
	}
	if [2]int{s.rows, s.errorRows} != want {
		t.Fatal(s.report)
	}
	t.Logf("%s: %+v", name, s.report)
}

func TestColebrookFrictionFactorReplays(t *testing.T) {
	extraFrictionReplays[float64](t, "colebrook", [2]int{24, 6})
	extraFrictionReplays[float32](t, "colebrook", [2]int{24, 6})
}

func TestChurchillFrictionFactorHaalandFrictionFactorReplays(t *testing.T) {
	extraFrictionReplays[float64](t, "friction_explicit", [2]int{40, 10})
	extraFrictionReplays[float32](t, "friction_explicit", [2]int{40, 10})
}

func TestReynoldsErrors(t *testing.T) {
	for _, c := range []struct {
		a    [3]float64
		name string
	}{{[3]float64{math.NaN(), 0, 0}, "q"}, {[3]float64{1, 0, 0}, "diameter"}, {[3]float64{1, 1, 0}, "viscosity"}, {[3]float64{1, math.Inf(1), 1}, "diameter"}, {[3]float64{1, 1, math.NaN()}, "viscosity"}} {
		_, e := Reynolds(c.a[0], c.a[1], c.a[2])
		if invalidName(e) != c.name {
			t.Fatal(c, e)
		}
	}
	if _, e := Reynolds(float32(math.MaxFloat32), 1, 1e-20); !errors.Is(e, ErrNoValue) {
		t.Fatal(e)
	}
}
