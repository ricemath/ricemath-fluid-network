package fluidnetwork

import (
	"math"
	"strings"
	"testing"
)

// Scenario Pump reference replay: gradients with exact inputs agree with tests/data/pump_uncertain_reference.tsv.
func TestUncertainPumpReferenceReplay(t *testing.T) {
	rows := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/pump_uncertain_reference.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		c := strings.Split(line, "\t")
		x, want := referenceList(t, c[2]), referenceList(t, c[3])
		f := PumpGainPropagate[float64]
		if c[0] == "pump_flow_at_head" {
			f = PumpFlowAtHeadPropagate[float64]
		}
		k := int(c[1][0] - '0')
		p, err := f(x, make([]float64, 5), nil)
		if err != nil || !p[k].Available() || p[k].StdDev != 0 {
			t.Fatalf("%s: %v %v", c[0], err, p[k])
		}
		for i := range want {
			if !closeTo(p[k].Gradient[i], want[i], 1e-9) {
				t.Fatalf("%s k %d component %d: %v want %v", c[0], k, i, p[k].Gradient[i], want[i])
			}
		}
		rows++
	}
	if rows != 48 {
		t.Fatalf("replayed %d rows", rows)
	}
}

// Scenario Pump _u form keeps the plain value and gives a std_dev; shutoff and bad input are errors.
func TestUncertainPumpForms(t *testing.T) {
	m := func(v float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: 0.01} }
	curve := [3]Measured[float64]{m(4), m(1), m(2)}
	g, err := PumpGainU(curve, m(1), m(1))
	plain, perr := PumpGain([3]float64{4, 1, 2}, 1, 1)
	if perr != nil {
		t.Fatal(perr)
	}
	if err != nil || g[0].Value != plain[0] || !(g[0].StdDev > 0) || math.IsNaN(g[1].StdDev) {
		t.Fatalf("gain %v %v", g, err)
	}
	q, err := PumpFlowAtHeadU(curve, m(1), m(3))
	pq, perr := PumpFlowAtHead([3]float64{4, 1, 2}, 1, 3)
	if perr != nil {
		t.Fatal(perr)
	}
	if err != nil || q[0].Value != pq[0] || !(q[0].StdDev > 0) {
		t.Fatalf("flow %v %v", q, err)
	}
	if _, serr := PumpFlowAtHeadU(curve, m(1), m(5)); serr == nil {
		t.Fatal("shutoff accepted")
	}
	if _, nerr := PumpGainU(curve, m(1), m(-1)); nerr == nil {
		t.Fatal("negative q accepted")
	}
	if _, lerr := PumpGainPropagate([]float64{4, 1, 2, 1}, []float64{0, 0, 0, 0}, nil); lerr == nil {
		t.Fatal("short input accepted")
	}
	p, err := PumpFlowAtHeadPropagate([]float64{4, 1, 2, 1, 3.99}, []float64{0, 0, 0, 0, 0.1}, nil)
	if err != nil || p[0].Warning == nil || p[0].Warning.Kind != "near_limit" {
		t.Fatalf("near shutoff: %v %v", p, err)
	}
}
