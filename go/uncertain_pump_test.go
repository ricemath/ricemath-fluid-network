package fluidnetwork

// Tests of the uncertain forms of PumpGain and PumpFlowAtHead. These functions are not in the
// reference table, so the gradients are checked against central differences of the plain call
// (TestUncertainFormsGradients) and the correlated variance (TestUncertainFormsCorrelatedVariance).
// The inputs are test numbers.

import "testing"

func pumpFormCases() []formCase {
	return []formCase{
		{
			"pump_gain",
			[]float64{4, 1, 2, 1.1, 1.3},
			func(x []float64) ([]float64, error) {
				return plain2(PumpGain([3]float64{x[0], x[1], x[2]}, x[3], x[4]))
			},
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				p, e := PumpGainPropagate(x, sd, c)
				return p[:], e
			},
		},
		{
			"pump_flow_at_head",
			[]float64{4, 1, 2, 1.1, 3},
			func(x []float64) ([]float64, error) {
				return plain2(PumpFlowAtHead([3]float64{x[0], x[1], x[2]}, x[3], x[4]))
			},
			func(x, sd []float64, c [][]float64) ([]Propagated[float64], error) {
				p, e := PumpFlowAtHeadPropagate(x, sd, c)
				return p[:], e
			},
		},
	}
}

// Scenario: the U forms give the bits of the plain result and pass the plain errors through.
func TestUncertainPumpUForms(t *testing.T) {
	curve := [3]Measured[float64]{mex(4), mex(1), mex(2)}
	g, err := PumpGainU(curve, mex(1), mex(1))
	pg, _ := PumpGain([3]float64{4, 1, 2}, 1, 1)
	if err != nil || g[0].Value != pg[0] || g[1].Value != pg[1] || g[0].StdDev != 0 {
		t.Fatalf("gain: %v %v", g, err)
	}
	m, _ := NewMeasured(1.0, 0.01)
	g, err = PumpGainU(curve, mex(1), m)
	if err != nil || g[0].StdDev <= 0 {
		t.Fatalf("gain sd: %v %v", g, err)
	}
	f, err := PumpFlowAtHeadU(curve, mex(1), mex(3))
	pf, _ := PumpFlowAtHead([3]float64{4, 1, 2}, 1, 3)
	if err != nil || f[0].Value != pf[0] || f[1].Value != pf[1] || f[0].StdDev != 0 {
		t.Fatalf("flow: %v %v", f, err)
	}
	if _, err = PumpFlowAtHeadU(curve, mex(1), mex(4)); err == nil {
		t.Fatal("head at the shutoff must be an error")
	}
	if _, err = PumpGainPropagate([]float64{4, 1, 2, 1}, []float64{0, 0, 0, 0}, nil); err == nil {
		t.Fatal("short slice must be an error")
	}
}

// Scenario: a head within 2 standard deviations of the shutoff gives the near_limit warning.
func TestUncertainPumpFlowNearShutoff(t *testing.T) {
	x := []float64{4, 1, 2, 1, 3.99}
	p, err := PumpFlowAtHeadPropagate(x, []float64{0, 0, 0, 0, 0.02}, nil)
	if err != nil || p[0].Warning == nil || p[0].Warning.Kind != "near_limit" || p[0].Warning.Input != "head" {
		t.Fatalf("near: %+v %v", p[0], err)
	}
	far, err := PumpFlowAtHeadPropagate([]float64{4, 1, 2, 1, 3}, []float64{0, 0, 0, 0, 0.02}, nil)
	if err != nil || far[0].Warning != nil || far[0].StdDev <= 0 {
		t.Fatalf("far: %+v %v", far[0], err)
	}
}
