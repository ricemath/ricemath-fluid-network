package fluidnetwork

// Tests of the uncertain forms of the friction and demand functions. The gradients are checked
// against central differences of the plain call (no typed reference values), the emitter flow
// also against tests/data/uncertain_reference.tsv.

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

type formCase struct {
	name  string
	x     []float64
	plain func(x []float64) ([]float64, error)
	prop  func(x, sd []float64, c [][]float64) ([]Propagated[float64], error)
}

func slice2(call func() ([2]Propagated[float64], error)) ([]Propagated[float64], error) {
	p, err := call()
	return p[:], err
}

func one(p Propagated[float64], err error) ([]Propagated[float64], error) {
	return []Propagated[float64]{p}, err
}

func plain2(a [2]float64, err error) ([]float64, error) { return a[:], err }

func formCases() []formCase {
	return append(append(frictionFormCases(), demandFormCases()...), qualityFormCases()...)
}

func frictionFormCases() []formCase {
	return []formCase{
		{
			"reynolds",
			[]float64{0.05, 0.2, 1e-6},
			func(x []float64) ([]float64, error) { v, e := Reynolds(x[0], x[1], x[2]); return []float64{v}, e },
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				return one(ReynoldsPropagate(x, sd, c))
			},
		},
		{
			"darcy_laminar",
			[]float64{1200, 0.002},
			func(x []float64) ([]float64, error) { v, e := DarcyFrictionFactor(x[0], x[1]); return []float64{v}, e },
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				return one(DarcyFrictionFactorPropagate(x, sd, c))
			},
		},
		{
			"darcy_transition",
			[]float64{3000, 0.002},
			func(x []float64) ([]float64, error) { v, e := DarcyFrictionFactor(x[0], x[1]); return []float64{v}, e },
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				return one(DarcyFrictionFactorPropagate(x, sd, c))
			},
		},
		{
			"darcy_turbulent",
			[]float64{1e5, 0.001},
			func(x []float64) ([]float64, error) { v, e := DarcyFrictionFactor(x[0], x[1]); return []float64{v}, e },
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				return one(DarcyFrictionFactorPropagate(x, sd, c))
			},
		},
		{
			"colebrook",
			[]float64{1e5, 0.001},
			func(x []float64) ([]float64, error) { return plain2(ColebrookFrictionFactor(x[0], x[1])) },
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				return slice2(func() ([2]Propagated[float64], error) { return ColebrookFrictionFactorPropagate(x, sd, c) })
			},
		},
		{
			"churchill",
			[]float64{1e5, 0.001},
			func(x []float64) ([]float64, error) {
				v, e := ChurchillFrictionFactor(x[0], x[1])
				return []float64{v}, e
			},
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				return one(ChurchillFrictionFactorPropagate(x, sd, c))
			},
		},
		{
			"haaland",
			[]float64{1e5, 0.001},
			func(x []float64) ([]float64, error) {
				v, e := HaalandFrictionFactor(x[0], x[1])
				return []float64{v}, e
			},
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				return one(HaalandFrictionFactorPropagate(x, sd, c))
			},
		},
		{
			"darcy_weisbach_loss",
			[]float64{0.1, 500, 0.3, 1e-4, 1e-6},
			func(x []float64) ([]float64, error) {
				return plain2(DarcyWeisbachLoss(x[0], x[1], x[2], x[3], x[4]))
			},
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				return slice2(func() ([2]Propagated[float64], error) { return DarcyWeisbachLossPropagate(x, sd, c) })
			},
		},
	}
}

func demandFormCases() []formCase {
	return []formCase{
		{
			"emitter_flow",
			[]float64{0.001, 0.5, 25},
			func(x []float64) ([]float64, error) { return plain2(EmitterFlow(x[0], x[1], x[2])) },
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				return slice2(func() ([2]Propagated[float64], error) { return EmitterFlowPropagate(x, sd, c) })
			},
		},
		{
			"pressure_demand",
			[]float64{0.01, 0, 20, 10, 1.5},
			func(x []float64) ([]float64, error) {
				return plain2(PressureDemand(x[0], x[1], x[2], x[3], x[4]))
			},
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				return slice2(func() ([2]Propagated[float64], error) { return PressureDemandPropagate(x, sd, c) })
			},
		},
	}
}

// Scenario correct gradient: the gradient with exact inputs equals central differences of the
// plain call, and the value has the bits of the plain result.
func TestUncertainFormsGradientMatchesDifferences(t *testing.T) {
	for _, c := range formCases() {
		got, err := c.prop(c.x, make([]float64, len(c.x)), nil)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		want, err := c.plain(c.x)
		if err != nil {
			t.Fatal(err)
		}
		for k := range got {
			if got[k].Value != want[k] || got[k].StdDev != 0 || len(got[k].Gradient) != len(c.x) {
				t.Fatalf("%s output %d: %v want value %v", c.name, k, got[k], want[k])
			}
			for i := range c.x {
				h := 1e-6 * math.Abs(c.x[i])
				if h == 0 {
					continue
				}
				hi, lo := append([]float64(nil), c.x...), append([]float64(nil), c.x...)
				hi[i] += h
				lo[i] -= h
				a, errA := c.plain(hi)
				b, errB := c.plain(lo)
				if errA != nil || errB != nil {
					t.Fatalf("%s: %v %v", c.name, errA, errB)
				}
				d := (a[k] - b[k]) / (2 * h)
				scale := math.Max(math.Abs(d), math.Abs(got[k].Gradient[i]))
				if scale > 0 && math.Abs(d-got[k].Gradient[i]) > 2e-5*scale+1e-12 {
					t.Fatalf("%s output %d input %d: gradient %v, difference %v", c.name, k, i, got[k].Gradient[i], d)
				}
			}
		}
	}
}

// Scenario correlated case: the variance is g C g with the full gradient, and it differs
// from the uncorrelated variance.
func TestUncertainFormsCorrelatedVariance(t *testing.T) {
	for _, c := range formCases() {
		n := len(c.x)
		sd := make([]float64, n)
		for i := range sd {
			sd[i] = 0.01 * math.Abs(c.x[i])
		}
		corr := identity(n)
		corr[n-2][n-1], corr[n-1][n-2] = 0.8, 0.8
		ind, err := c.prop(c.x, sd, nil)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		cor, err := c.prop(c.x, sd, corr)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		for k := range ind {
			if !ind[k].Available() || !cor[k].Available() {
				continue
			}
			v := 0.0
			g := cor[k].Gradient
			for i := range g {
				for j := range g {
					v += g[i] * g[j] * sd[i] * sd[j] * corr[i][j]
				}
			}
			if math.Abs(math.Sqrt(v)-float64(cor[k].StdDev)) > 1e-9*math.Sqrt(v) {
				t.Fatalf("%s output %d: std_dev %v, g C g gives %v", c.name, k, cor[k].StdDev, math.Sqrt(v))
			}
			if g[n-2] != 0 && g[n-1] != 0 && closeTo(float64(ind[k].StdDev), float64(cor[k].StdDev), 1e-12) {
				t.Fatalf("%s output %d: the correlation has no effect", c.name, k)
			}
		}
	}
}

// Scenario new forms agree with reference data: the emitter flow replays the reference table.
func TestUncertainReferenceEmitterFlow(t *testing.T) {
	rows := 0
	for _, line := range strings.Split(docsRead(t, referenceCopy), "\n") {
		c := strings.Split(line, "\t")
		if len(c) < 4 || c[0] != "emitter_flow" {
			continue
		}
		k, err := strconv.Atoi(c[1])
		if err != nil {
			t.Fatal(err)
		}
		x, want := referenceList(t, c[2]), referenceList(t, c[3])
		p, err := EmitterFlowPropagate(x, make([]float64, len(x)), nil)
		if err != nil || !p[k].Available() {
			t.Fatalf("emitter_flow: %v", err)
		}
		for i := range want {
			if !closeTo(p[k].Gradient[i], want[i], 1e-9) {
				t.Fatalf("row %d component %d: %v want %v", rows, i, p[k].Gradient[i], want[i])
			}
		}
		rows++
	}
	if rows != 24 {
		t.Fatalf("replayed %d rows", rows)
	}
}

// Scenario seam and near-limit cases of the new forms.
func TestUncertainFormsSeamAndNearLimit(t *testing.T) {
	// Emitter at pressure 0: corner, near_limit on pressure, slope unavailable (it jumps).
	e, err := EmitterFlowPropagate([]float64{0.001, 0.5, 0.2}, []float64{0, 0, 0.5}, nil)
	if err != nil || e[0].Warning == nil || e[0].Warning.Input != "pressure" {
		t.Fatalf("emitter seam: %v %v", e, err)
	}
	var ue *UnavailableError
	if e[1].Available() || !errors.As(e[1].Err, &ue) {
		t.Fatalf("emitter slope should be unavailable: %v", e[1])
	}
	// Pressure demand near p_min and near p_required.
	for _, p := range []struct {
		pressure float64
		input    string
	}{{0.1, "p_min"}, {19.9, "p_required"}} {
		d, err := PressureDemandPropagate([]float64{0.01, 0, 20, p.pressure, 1.5}, []float64{0, 0, 0, 0.5, 0}, nil)
		if err != nil || d[0].Warning == nil || d[0].Warning.Input != p.input {
			t.Fatalf("demand seam %s: %v %v", p.input, d, err)
		}
	}
}

// Scenario seam and near-limit cases of the friction forms.
func TestUncertainFrictionSeamAndNearLimit(t *testing.T) {
	// Friction factor across 2000: seam warning on re; the factor is continuous.
	f, err := DarcyFrictionFactorPropagate([]float64{2010, 0.002}, []float64{50, 0}, nil)
	if err != nil || f.Warning == nil || f.Warning.Input != "re" {
		t.Fatalf("friction seam: %v %v", f, err)
	}
	// Near the upper limit of the relative roughness.
	for name, call := range map[string]func() (Propagated[float64], error){
		"churchill": func() (Propagated[float64], error) {
			return ChurchillFrictionFactorPropagate([]float64{1e5, 0.99}, []float64{0, 0.1}, nil)
		},
		"haaland": func() (Propagated[float64], error) {
			return HaalandFrictionFactorPropagate([]float64{1e5, 0.99}, []float64{0, 0.1}, nil)
		},
	} {
		p, cerr := call()
		if cerr != nil || p.Warning == nil || p.Warning.Input != "rel_roughness" {
			t.Fatalf("%s limit: %v %v", name, p, cerr)
		}
	}
	cb, err := ColebrookFrictionFactorPropagate([]float64{1e5, 0.99}, []float64{0, 0.1}, nil)
	if err != nil || cb[0].Warning == nil || cb[0].Warning.Input != "rel_roughness" {
		t.Fatalf("colebrook limit: %v %v", cb, err)
	}
	// Reynolds number at q = 0 with an uncertain flow: near_limit on q.
	r, err := ReynoldsPropagate([]float64{0.001, 0.2, 1e-6}, []float64{0.01, 0, 0}, nil)
	if err != nil || r.Warning == nil || r.Warning.Input != "q" {
		t.Fatalf("reynolds seam: %v %v", r, err)
	}
	// Loss at zero flow follows the linear law: both outputs are available.
	z, err := DarcyWeisbachLossPropagate([]float64{0, 500, 0.3, 1e-4, 1e-6}, []float64{0.5, 0, 0, 0, 0}, nil)
	if err != nil || !z[0].Available() || !z[1].Available() {
		t.Fatalf("loss at zero flow: %v %v", z, err)
	}
	// Loss with Re across the knot: head available with a warning on q.
	l, err := DarcyWeisbachLossPropagate([]float64{0.0011, 500, 0.3, 1e-4, 1e-6}, []float64{0.0002, 0, 0, 0, 0}, nil)
	if err != nil || (l[0].Available() && l[0].Warning == nil) {
		t.Fatalf("loss seam: %v %v", l, err)
	}
}

// Scenario plain call unchanged and U forms: errors of the plain call pass through, the U form
// has the plain value, and bad input sizes or matrices are refused.
func TestUncertainFormsUAndErrors(t *testing.T) {
	u, err := ReynoldsU(mex(0.05), mex(0.2), mex(1e-6))
	plain, perr := Reynolds(0.05, 0.2, 1e-6)
	if perr != nil {
		t.Fatal(perr)
	}
	if err != nil || u.Value != plain || u.StdDev != 0 {
		t.Fatalf("reynolds U: %v %v", u, err)
	}
	m, merr := NewMeasured(0.05, 0.001)
	if merr != nil {
		t.Fatal(merr)
	}
	u, err = ReynoldsU(m, mex(0.2), mex(1e-6))
	if err != nil || u.StdDev <= 0 {
		t.Fatalf("reynolds U sd: %v %v", u, err)
	}
}

// Scenario U forms accept the plain inputs and bad sizes or matrices are refused.
func TestUncertainFormsURefusals(t *testing.T) {
	var ie *InvalidInputError
	if _, e := DarcyFrictionFactorU(mex(-1), mex(0.001)); !errors.As(e, &ie) {
		t.Fatalf("plain error: %v", e)
	}
	if _, e := HaalandFrictionFactorU(mex(1e5), mex(0.001)); e != nil {
		t.Fatal(e)
	}
	if _, e := ChurchillFrictionFactorU(mex(1e5), mex(0.001)); e != nil {
		t.Fatal(e)
	}
	if _, e := ColebrookFrictionFactorU(mex(1e5), mex(0.001)); e != nil {
		t.Fatal(e)
	}
	if _, e := DarcyWeisbachLossU(mex(0.1), mex(500), mex(0.3), mex(1e-4), mex(1e-6)); e != nil {
		t.Fatal(e)
	}
	if _, e := EmitterFlowU(mex(0.001), mex(0.5), mex(25)); e != nil {
		t.Fatal(e)
	}
	if _, e := PressureDemandU(mex(0.01), mex(0), mex(20), mex(10), mex(1)); e != nil {
		t.Fatal(e)
	}
	if _, e := ReynoldsPropagate([]float64{1, 2}, []float64{0, 0}, nil); !errors.As(e, &ie) {
		t.Fatalf("length: %v", e)
	}
	var se *InvalidStdDevError
	if _, e := EmitterFlowPropagate([]float64{0.001, 0.5, 25}, []float64{0, -1, 0}, nil); !errors.As(e, &se) {
		t.Fatalf("std_dev: %v", e)
	}
	bad := identity(3)
	bad[0][1] = 0.5
	var ce *InvalidCorrelationError
	if _, e := ReynoldsPropagate([]float64{0.05, 0.2, 1e-6}, []float64{0, 0, 0}, bad); !errors.As(e, &ce) {
		t.Fatalf("matrix: %v", e)
	}
}

// Scenario the float32 instantiation of a U form has the plain value.
func TestUncertainFormsUFloat32(t *testing.T) {
	f32, err := DarcyFrictionFactorU(ExactMeasured(float32(1e5)), ExactMeasured(float32(0.001)))
	pf32, perr32 := DarcyFrictionFactor(float32(1e5), float32(0.001))
	if perr32 != nil {
		t.Fatal(perr32)
	}
	if err != nil || f32.Value != pf32 {
		t.Fatalf("f32: %v %v", f32, err)
	}
}
