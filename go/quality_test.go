package fluidnetwork

import (
	"math"
	"testing"
)

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-12*(1+math.Abs(b)) }

func TestBulkDecayAndWallRate(t *testing.T) {
	c, err := BulkDecay(1.0, math.Ln2/10, 10)
	epsRequire(t, err == nil && near(c, 0.5), "half life")
	_, err = BulkDecay(1.0, math.NaN(), 0)
	epsRequire(t, err != nil, "bad decay input")
	k, err := WallRateFirstOrder(1e-6, 1e-6, 0.1)
	epsRequire(t, err == nil && near(k, 1e-5), "kw = kf")
}

func TestNodeMixAndTravelTime(t *testing.T) {
	c, err := NodeMix([]float64{1, 3}, []float64{10, 20})
	epsRequire(t, err == nil && c == 17.5, "mix")
	_, err = NodeMix([]float64{0}, []float64{10})
	epsRequire(t, err != nil, "zero total inflow")
	tt, err := PipeTravelTime(100.0, 2.0, 1.0)
	epsRequire(t, err == nil && near(tt, 100*math.Pi), "travel time")
}

func TestPipeStepOutletLag(t *testing.T) {
	c, err := PipeStepOutletLag(0.0, 1.0, 0.0, 100.0, 100.0)
	epsRequire(t, err == nil && c == 1, "front arrived")
	c, err = PipeStepOutletLag(4.0, 1.0, 0.01, 100.0, 50.0)
	epsRequire(t, err == nil && near(c, 4*math.Exp(-0.5)), "old reacts for time")
}

func TestTankCmixStep(t *testing.T) {
	c, err := TankCmixStep(100.0, 0.0, 1.0, 1.0, 1.0, 100.0)
	epsRequire(t, err == nil && near(c, 1-math.Exp(-1)), "constant volume")
	// Filling: C = Cin + (C0-Cin) (V/V_end)^(Qin/net).
	c, err = TankCmixStep(100.0, 2.0, 6.0, 3.0, 1.0, 50.0)
	epsRequire(t, err == nil && near(c, 6+(2-6)*math.Pow(100.0/200.0, 3.0/2.0)), "filling")
	_, err = TankCmixStep(100.0, 2.0, 6.0, 0.0, 1.0, 100.0)
	epsRequire(t, err != nil, "emptied tank")
}

func TestTankFifoLifoOutflow(t *testing.T) {
	v, c := []float64{1, 1}, []float64{2, 4}
	got, err := TankFifoOutflow(v, c, 1.5)
	epsRequire(t, err == nil && near(got, 8.0/3), "fifo")
	got, err = TankLifoOutflow(v, c, 1.5)
	epsRequire(t, err == nil && near(got, 10.0/3), "lifo")
	_, err = TankFifoOutflow(v, c, 2.5)
	epsRequire(t, err != nil, "bad out volume")
}
