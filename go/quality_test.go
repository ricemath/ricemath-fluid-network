package fluidnetwork

import (
	"math"
	"testing"
)

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-12*(1+math.Abs(b)) }

func TestBulkDecayAndWallRate(t *testing.T) {
	c, err := BulkDecay(1.0, math.Ln2/10, 10)
	epsRequire(t, err == nil && near(c, 0.5), "half life")
	c, err = BulkDecay(2.0, -0.1, 5)
	epsRequire(t, err == nil && near(c, 2*math.Exp(0.5)), "growth")
	for _, bad := range [][3]float64{{-1, 0, 0}, {1, math.NaN(), 0}, {1, 0, -1}} {
		_, err = BulkDecay(bad[0], bad[1], bad[2])
		epsRequire(t, err != nil, "bad decay input")
	}
	_, err = BulkDecay(math.MaxFloat64, -1000, 1)
	epsRequire(t, err != nil, "overflow")
	k, err := WallRateFirstOrder(1e-6, 1e-6, 0.1)
	epsRequire(t, err == nil && near(k, 1e-5), "kw = kf")
	for _, bad := range [][3]float64{{-1, 1, 1}, {1, 0, 1}, {1, 1, 0}} {
		_, err = WallRateFirstOrder(bad[0], bad[1], bad[2])
		epsRequire(t, err != nil, "bad wall input")
	}
}

func TestNodeMixAndTravelTime(t *testing.T) {
	c, err := NodeMix([]float64{1, 3}, []float64{10, 20})
	epsRequire(t, err == nil && c == 17.5, "mix")
	for _, bad := range [][2][]float64{{{0}, {10}}, {{1}, {1, 2}}, {{}, {}}, {{-1, 2}, {1, 1}}, {{1}, {-1}}} {
		_, err = NodeMix(bad[0], bad[1])
		epsRequire(t, err != nil, "bad mix")
	}
	tt, err := PipeTravelTime(100.0, 2.0, 1.0)
	epsRequire(t, err == nil && near(tt, 100*math.Pi), "travel time")
	_, err = PipeTravelTime(100.0, 0.0, 1.0)
	epsRequire(t, err != nil, "zero diameter")
}

func TestPipeStepOutletLag(t *testing.T) {
	c, err := PipeStepOutletLag(0.0, 1.0, 0.0, 100.0, 100.0)
	epsRequire(t, err == nil && c == 1, "front arrived")
	c, err = PipeStepOutletLag(0.0, 1.0, 0.0, 100.0, 99.0)
	epsRequire(t, err == nil && c == 0, "before front")
	c, err = PipeStepOutletLag(4.0, 1.0, 0.01, 100.0, 50.0)
	epsRequire(t, err == nil && near(c, 4*math.Exp(-0.5)), "old reacts for time")
	c, err = PipeStepOutletLag(4.0, 2.0, 0.01, 100.0, 500.0)
	epsRequire(t, err == nil && near(c, 2*math.Exp(-1)), "new reacts for travel time")
	_, err = PipeStepOutletLag(0.0, 1.0, 0.0, 0.0, 1.0)
	epsRequire(t, err != nil, "zero travel time")
}

func TestTankCmixStep(t *testing.T) {
	c, err := TankCmixStep(100.0, 0.0, 1.0, 1.0, 1.0, 100.0)
	epsRequire(t, err == nil && near(c, 1-math.Exp(-1)), "constant volume")
	// Filling: C = Cin + (C0-Cin) (V/V_end)^(Qin/net).
	c, err = TankCmixStep(100.0, 2.0, 6.0, 3.0, 1.0, 50.0)
	epsRequire(t, err == nil && near(c, 6+(2-6)*math.Pow(100.0/200.0, 3.0/2.0)), "filling")
	c, err = TankCmixStep(100.0, 2.0, 6.0, 0.0, 1.0, 0.0)
	epsRequire(t, err == nil && c == 2, "zero dt")
	_, err = TankCmixStep(100.0, 2.0, 6.0, 0.0, 1.0, 100.0)
	epsRequire(t, err != nil, "emptied tank")
	_, err = TankCmixStep(0.0, 2.0, 6.0, 1.0, 1.0, 1.0)
	epsRequire(t, err != nil, "zero volume")
}

func TestTankFifoLifoOutflow(t *testing.T) {
	v, c := []float64{1, 1}, []float64{2, 4}
	got, err := TankFifoOutflow(v, c, 1.5)
	epsRequire(t, err == nil && near(got, 8.0/3), "fifo")
	got, err = TankLifoOutflow(v, c, 1.5)
	epsRequire(t, err == nil && near(got, 10.0/3), "lifo")
	got, err = TankFifoOutflow(v, c, 2)
	epsRequire(t, err == nil && got == 3, "whole tank")
	for _, out := range []float64{0, -1, 2.5} {
		_, err = TankFifoOutflow(v, c, out)
		epsRequire(t, err != nil, "bad out volume")
		_, err = TankLifoOutflow(v, c, out)
		epsRequire(t, err != nil, "bad out volume lifo")
	}
	_, err = TankFifoOutflow(v, c[:1], 1)
	epsRequire(t, err != nil, "length mismatch")
	_, err = TankLifoOutflow([]float64{1, -1}, c, 1.5)
	epsRequire(t, err != nil, "negative segment")
}
