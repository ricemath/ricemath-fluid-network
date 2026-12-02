package fluidnetwork

import (
	"errors"
	"math"
	"os"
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
		count [3]int
	}{
		{"reynolds", func(a []T) (T, error) { return Reynolds(a[0], a[1], a[2]) }, [3]int{56, 2, 54}},
		{"darcy_friction_factor", func(a []T) (T, error) { return DarcyFrictionFactor(a[0], a[1]) }, [3]int{92, 2, 32}},
		{"darcy_weisbach_loss", func(a []T) (T, error) { v, e := DarcyWeisbachLoss(a[1], a[2], a[3], a[4], a[5]); return at(v, a[0]), e }, [3]int{71, 5, 21}},
	} {
		if got := counts(replay(t, c.name, c.f)); got != c.count {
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
	tiny := math.Ldexp(1, -1022)
	if is32[T]() {
		tiny = math.Ldexp(1, -126)
	}
	s := tally{last: make(map[string][2]float64), eps: float64(epsilon[T]()), tiny: tiny}
	for _, f := range table.Rows {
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
		var y T
		var e error
		if base == "colebrook" {
			v, er := ColebrookFrictionFactor(a[1], a[2])
			y, e = at(v, a[0]), er
		} else {
			y, e = explicitLaw(f[0], a[0], a[1])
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

func TestColebrookFrictionFactorSlopeAndSwameeJain(t *testing.T) {
	for _, re := range []float64{4001, 1e4, 3e4, 1e5, 1e6, 1e7, 1e8} {
		for _, r := range []float64{0, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.05} {
			v := val(ColebrookFrictionFactor(re, r))
			sj, e := DarcyFrictionFactor(re, r)
			hi := val(ColebrookFrictionFactor(re*(1+1e-4), r))[0]
			lo := val(ColebrookFrictionFactor(re*(1-1e-4), r))[0]
			if e != nil || math.Abs(v[0]-sj)/sj > 0.05 || v[1] >= 0 || math.Abs((v[1]-(hi-lo)/(2e-4*re))/v[1]) > 1e-5 {
				t.Fatal(re, r, v, sj, e)
			}
		}
	}
}

func TestDarcyFrictionFactorKnotsAndMonotonicity(t *testing.T) {
	for _, r := range []float64{0, 1e-4, 0.01} {
		prev := math.Inf(1)
		for _, re := range []float64{4000, 1e4, 1e5, 1e8} {
			f, e := DarcyFrictionFactor(re, r)
			if e != nil || f >= prev {
				t.Fatal(re, r, f, e)
			}
			prev = f
		}
		for _, k := range []float64{2000, 4000} {
			l, _ := DarcyFrictionFactor(k*(1-2*epsilon[float64]()), r)
			h, _ := DarcyFrictionFactor(k*(1+2*epsilon[float64]()), r)
			if rel(l, h) > 1e-12 {
				t.Fatal(k, l, h)
			}
		}
	}
	for _, re := range []float64{4000, 1e5, 1e8} {
		prev := 0.0
		for _, r := range []float64{0, 1e-4, 0.001, 0.01} {
			f, e := DarcyFrictionFactor(re, r)
			if e != nil || f <= prev {
				t.Fatal(re, r, f, e)
			}
			prev = f
		}
	}
}

func TestDarcyWeisbachLossSymmetryAndLaminar(t *testing.T) {
	for _, q := range []float64{1e-9, 1e-6, 1e-4, 0.0005, 0.001, 0.05, 2} {
		h := val(DarcyWeisbachLoss(q, 80, 0.2, 1e-4, 1e-6))
		n := val(DarcyWeisbachLoss(-q, 80, 0.2, 1e-4, 1e-6))
		if math.Float64bits(n[0]) != math.Float64bits(-h[0]) || math.Float64bits(n[1]) != math.Float64bits(h[1]) {
			t.Fatal(q, h, n)
		}
		if q <= 1e-4 {
			twice := val(DarcyWeisbachLoss(2*q, 80, 0.2, 1e-4, 1e-6))
			if rel(twice[0], 2*h[0]) > 4*epsilon[float64]() || twice[1] != h[1] {
				t.Fatal(q, twice)
			}
		}
	}
	z := val(DarcyWeisbachLoss(0.0, 80, 0.2, 1e-4, 1e-6))
	want := 128 * 1e-6 * 80 / (gravity * math.Pi * math.Pow(0.2, 4))
	if math.Float64bits(z[0]) != 0 || math.Abs(z[1]-want) > 8*ulp(want) {
		t.Fatal(z, want)
	}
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

func explicitProperties[T Float](t *testing.T) {
	t.Helper()
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	text, e := os.ReadFile(filepath.Join("..", "tests", "data", "friction_explicit"+suffix))
	if e != nil {
		t.Fatal(e)
	}
	gap := 0.0
	for _, l := range strings.Split(string(text), "\n") {
		if g, ok := strings.CutPrefix(l, "# G: "); ok {
			gap = num(g)
		}
	}
	if gap <= 0 {
		t.Fatal("missing gap")
	}
	for _, name := range []string{"churchill_friction_factor", "haaland_friction_factor"} {
		for _, re := range []float64{1e4, 3e4, 1e5, 1e6, 1e7, 1e8} {
			prev := T(0)
			for _, r := range []float64{1e-6, 1e-5, 1e-4, 1e-3, 1e-2} {
				v, e := explicitLaw(name, T(re), T(r))
				c, ce := ColebrookFrictionFactor(T(re), T(r))
				if e != nil || ce != nil || v <= prev || float64(abs(v-c[0])/c[0]) > gap {
					t.Fatal(name, re, r, v, c, e, ce)
				}
				prev = v
			}
		}
		if _, e := explicitLaw(name, T(0), T(-1)); invalidName(e) != "re" {
			t.Fatal(e)
		}
		if _, e := explicitLaw(name, T(1), T(math.NaN())); invalidName(e) != "rel_roughness" {
			t.Fatal(e)
		}
	}
	for _, re := range []float64{0.1, 1, 10, 100} {
		for _, r := range []float64{0, 1e-4, 0.05, 1} {
			v, e := ChurchillFrictionFactor(T(re), T(r))
			if e != nil || math.Abs(float64(v)/(64/re)-1) > 1e-3 {
				t.Fatal(re, r, v, e)
			}
		}
	}
	if _, e := HaalandFrictionFactor(T(1), T(0)); !errors.Is(e, ErrNoValue) {
		t.Fatal(e)
	}
}

func TestChurchillFrictionFactorHaalandFrictionFactorProperties(t *testing.T) {
	explicitProperties[float64](t)
	explicitProperties[float32](t)
}
