package fluidnetwork

// Tests of the uncertain forms of the quality functions, the one-point pump curve and the
// Darcy-Weisbach loss with the Colebrook factor. These functions are not in the reference
// table, so the gradients are checked against central differences of the plain call in
// TestUncertainFormsGradients (cases below) and the variance in
// TestUncertainFormsCorrelatedVariance. The inputs are test numbers.

import (
	"errors"
	"testing"
)

func scalarCase(name string, x []float64, plain func(x []float64) (float64, error),
	prop func(x, sd []float64, c [][]float64) (Propagated[float64], error),
) formCase {
	return formCase{
		name, x,
		func(x []float64) ([]float64, error) { v, e := plain(x); return []float64{v}, e },
		func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) { return one(prop(x, sd, c)) },
	}
}

func qualityFormCases() []formCase {
	return []formCase{
		scalarCase("bulk_decay", []float64{2.5, 1e-4, 3600},
			func(x []float64) (float64, error) { return BulkDecay(x[0], x[1], x[2]) }, BulkDecayPropagate[float64]),
		scalarCase("wall_rate_first_order", []float64{1e-6, 2e-6, 0.1},
			func(x []float64) (float64, error) { return WallRateFirstOrder(x[0], x[1], x[2]) }, WallRateFirstOrderPropagate[float64]),
		scalarCase("pipe_travel_time", []float64{500, 0.3, 0.05},
			func(x []float64) (float64, error) { return PipeTravelTime(x[0], x[1], x[2]) }, PipeTravelTimePropagate[float64]),
		scalarCase("pipe_step_outlet_lag_before", []float64{1, 0.5, 1e-4, 100, 40},
			func(x []float64) (float64, error) { return PipeStepOutletLag(x[0], x[1], x[2], x[3], x[4]) }, PipeStepOutletLagPropagate[float64]),
		scalarCase("pipe_step_outlet_lag_after", []float64{1, 0.5, 1e-4, 100, 160},
			func(x []float64) (float64, error) { return PipeStepOutletLag(x[0], x[1], x[2], x[3], x[4]) }, PipeStepOutletLagPropagate[float64]),
		scalarCase("tank_cmix_step", []float64{100, 2, 0.5, 0.03, 0.01, 600},
			func(x []float64) (float64, error) { return TankCmixStep(x[0], x[1], x[2], x[3], x[4], x[5]) }, TankCmixStepPropagate[float64]),
		{
			"pump_curve_one_point",
			[]float64{0.05, 30},
			func(x []float64) ([]float64, error) { v, e := PumpCurveOnePoint(x[0], x[1]); return v[:], e },
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				p, e := PumpCurveOnePointPropagate(x, sd, c)
				return p[:], e
			},
		},
		{
			"darcy_weisbach_loss_cw_turbulent",
			[]float64{0.1, 500, 0.3, 1e-4, 1e-6},
			func(x []float64) ([]float64, error) { return plain2(DarcyWeisbachLossCw(x[0], x[1], x[2], x[3], x[4])) },
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				return slice2(func() ([2]Propagated[float64], error) { return DarcyWeisbachLossCwPropagate(x, sd, c) })
			},
		},
		{
			"darcy_weisbach_loss_cw_laminar",
			[]float64{0.0003, 500, 0.3, 1e-4, 1e-6},
			func(x []float64) ([]float64, error) { return plain2(DarcyWeisbachLossCw(x[0], x[1], x[2], x[3], x[4])) },
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				return slice2(func() ([2]Propagated[float64], error) { return DarcyWeisbachLossCwPropagate(x, sd, c) })
			},
		},
	}
}

// Scenario: U forms give the bits of the plain result, the plain errors pass through.
func TestUncertainQualityUForms(t *testing.T) {
	b, err := BulkDecayU(mex(2.5), mex(1e-4), mex(3600))
	pb, perr := BulkDecay(2.5, 1e-4, 3600)
	if perr != nil {
		t.Fatal(perr)
	}
	if err != nil || b.Value != pb || b.StdDev != 0 {
		t.Fatalf("bulk: %v %v", b, err)
	}
	m, merr := NewMeasured(0.05, 0.001)
	if merr != nil {
		t.Fatal(merr)
	}
	pu, err := PumpCurveOnePointU(m, mex(30))
	pp, perr := PumpCurveOnePoint(0.05, 30.0)
	if perr != nil {
		t.Fatal(perr)
	}
	if err != nil || pu[0].Value != pp[0] || pu[1].Value != pp[1] || pu[2].Value != pp[2] || pu[2].StdDev != 0 || pu[1].StdDev <= 0 {
		t.Fatalf("pump: %v %v", pu, err)
	}
	c, err := DarcyWeisbachLossCwU(mex(0.1), mex(500), mex(0.3), mex(1e-4), mex(1e-6))
	pc, perr := DarcyWeisbachLossCw(0.1, 500.0, 0.3, 1e-4, 1e-6)
	if perr != nil {
		t.Fatal(perr)
	}
	if err != nil || c[0].Value != pc[0] || c[1].Value != pc[1] {
		t.Fatalf("cw: %v %v", c, err)
	}
}

// Scenario: the other U forms and the plain errors.
func TestUncertainQualityUFormsOthers(t *testing.T) {
	if _, err := WallRateFirstOrderU(mex(1e-6), mex(2e-6), mex(0.1)); err != nil {
		t.Fatal(err)
	}
	if _, err := PipeTravelTimeU(mex(500), mex(0.3), mex(0.05)); err != nil {
		t.Fatal(err)
	}
	if _, err := PipeStepOutletLagU(mex(1), mex(0.5), mex(1e-4), mex(100), mex(40)); err != nil {
		t.Fatal(err)
	}
	if _, err := TankCmixStepU(mex(100), mex(2), mex(0.5), mex(0.03), mex(0.01), mex(600)); err != nil {
		t.Fatal(err)
	}
	var ie *InvalidInputError
	if _, err := PipeTravelTimeU(mex(500), mex(0.3), mex(0)); !errors.As(err, &ie) {
		t.Fatalf("plain error: %v", err)
	}
	if _, err := BulkDecayPropagate([]float64{1, 2}, []float64{0, 0}, nil); !errors.As(err, &ie) {
		t.Fatalf("length: %v", err)
	}
	f32, err := BulkDecayU(ExactMeasured(float32(2.5)), ExactMeasured(float32(1e-4)), ExactMeasured(float32(3600)))
	pf32, perr := BulkDecay(float32(2.5), float32(1e-4), float32(3600))
	if perr != nil {
		t.Fatal(perr)
	}
	if err != nil || f32.Value != pf32 {
		t.Fatalf("f32: %v %v", f32, err)
	}
}

// Scenario: near-limit and seam cases of the new forms.
func TestUncertainQualityNearLimitAndSeam(t *testing.T) {
	// Concentration near 0: near_limit on c0.
	p, err := BulkDecayPropagate([]float64{0.01, 1e-4, 3600}, []float64{0.01, 0, 0}, nil)
	if err != nil || p.Warning == nil || p.Warning.Input != "c0" {
		t.Fatalf("bulk limit: %v %v", p, err)
	}
	// Outlet lag with time inside 2 sd of travel_time: the branch jumps, so the output is unavailable.
	l, err := PipeStepOutletLagPropagate([]float64{1, 0.5, 1e-4, 100, 100}, []float64{0, 0, 0, 0, 1}, nil)
	var ne *NoOutputError
	if !errors.As(err, &ne) || l.Available() {
		t.Fatalf("lag jump: %v %v", l, err)
	}
	// Equal old and new concentration and k = 0: no step, a corner with a seam warning.
	l, err = PipeStepOutletLagPropagate([]float64{1, 1, 0, 100, 100}, []float64{0, 0, 0, 0, 1}, nil)
	if err != nil || l.Warning == nil || l.Warning.Input != "time" {
		t.Fatalf("lag corner: %v %v", l, err)
	}
}

// Scenario: seam cases of the tank mix, pump and loss forms.
func TestUncertainQualitySeams(t *testing.T) {
	// Tank mix at inflow = outflow: near_limit on inflow, value continuous.
	c, err := TankCmixStepPropagate([]float64{100, 2, 0.5, 0.02, 0.02, 600}, []float64{0, 0, 0, 0.001, 0, 0}, nil)
	if err != nil || c.Warning == nil || c.Warning.Input != "inflow" {
		t.Fatalf("cmix seam: %v %v", c, err)
	}
	// Pump curve with a flow near 0: near_limit on flow.
	u, err := PumpCurveOnePointPropagate([]float64{0.001, 30}, []float64{0.001, 0}, nil)
	if err != nil || u[0].Warning == nil || u[0].Warning.Input != "flow" {
		t.Fatalf("pump limit: %v %v", u, err)
	}
	// Loss with Colebrook across the knot: head available with a warning, or unavailable.
	w, err := DarcyWeisbachLossCwPropagate([]float64{0.0011, 500, 0.3, 1e-4, 1e-6}, []float64{0.0002, 0, 0, 0, 0}, nil)
	if err != nil || (w[0].Available() && w[0].Warning == nil) {
		t.Fatalf("cw seam: %v %v", w, err)
	}
	// Zero flow follows the linear law.
	z, err := DarcyWeisbachLossCwPropagate([]float64{0, 500, 0.3, 1e-4, 1e-6}, []float64{0.5, 0, 0, 0, 0}, nil)
	if err != nil || !z[0].Available() || !z[1].Available() {
		t.Fatalf("cw zero flow: %v %v", z, err)
	}
}
