package fluidnetwork

import (
	"math"
	"testing"
)

// The tests use closed forms: for a cylinder or a linear curve, time = volume gap / inflow.
func TestTankEventTimeLinClosedForm(t *testing.T) {
	tank := Tank[float64]{Elevation: 0, InitLevel: 1, MinLevel: 0, MaxLevel: 4, Diameter: 2}
	a, _ := TankArea(&tank)
	got, ok, err := TankEventTimeLin(&tank, 1, 4, 0.02)
	epsRequire(t, err == nil && ok, "up")
	epsRequire(t, math.Abs(got-3*a/0.02) <= 1e-9*got, "time up")
	got, ok, err = TankEventTimeLin(&tank, 3, 1, -0.5)
	epsRequire(t, err == nil && ok && math.Abs(got-2*a/0.5) <= 1e-9*got, "time down")
	got, ok, err = TankEventTimeLin(&tank, 2, 2, 0.1)
	epsRequire(t, err == nil && ok && got == 0, "same level")
	for _, q := range []float64{0, -0.02} {
		_, ok, err = TankEventTimeLin(&tank, 1, 4, q)
		epsRequire(t, err == nil && !ok, "no event")
	}
	_, _, err = TankEventTimeLin(&tank, 1, 5, 1)
	epsRequire(t, err != nil, "target outside")
	_, _, err = TankEventTimeLin(&tank, 1, 4, math.NaN())
	epsRequire(t, err != nil, "nan inflow")
}

func TestCurveTankEventTimeLinPiecewise(t *testing.T) {
	curve := [][2]float64{{0, 0}, {2, 2}, {4, 8}}
	got, ok, err := CurveTankEventTimeLin(curve, 1, 4, 2)
	epsRequire(t, err == nil && ok && got == 3.5, "piecewise gap")
	got, ok, err = CurveTankEventTimeLin(curve, 4, 0, -4)
	epsRequire(t, err == nil && ok && got == 2, "down")
	_, ok, err = CurveTankEventTimeLin(curve, 1, 4, 0)
	epsRequire(t, err == nil && !ok, "zero inflow")
	_, _, err = CurveTankEventTimeLin(curve, 1, 9, 1)
	epsRequire(t, err != nil, "target outside")
	_, _, err = CurveTankEventTimeLin(curve[:1], 1, 1, 1)
	epsRequire(t, err != nil, "short curve")
}

func TestEventStepCuts(t *testing.T) {
	v, err := EventStep(10.0, 3.0, true)
	epsRequire(t, err == nil && v == 3, "cut")
	v, err = EventStep(10.0, 30.0, true)
	epsRequire(t, err == nil && v == 10, "later event")
	v, err = EventStep(10.0, 0.0, false)
	epsRequire(t, err == nil && v == 10, "no event")
	for _, dt := range []float64{0, -1, math.Inf(1)} {
		_, err = EventStep(dt, 1, true)
		epsRequire(t, err != nil, "bad dt")
	}
	var f32 float32
	f32, err = EventStep[float32](5, 2, true)
	epsRequire(t, err == nil && f32 == 2, "float32")
}
