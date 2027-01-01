package fluidnetwork

import (
	"errors"
	"math"
	"testing"
)

func TestTankEventTimeLin(t *testing.T) {
	tank := Tank[float64]{InitLevel: 1, MaxLevel: 4, Diameter: 2}
	a, err := TankArea(&tank)
	epsRequire(t, err == nil, "area")
	got, ok, err := TankEventTimeLin(&tank, 1, 4, 0.02)
	epsRequire(t, err == nil && ok && math.Abs(got-3*a/0.02) <= 1e-9*got, "up")
	_, ok, err = TankEventTimeLin(&tank, 1, 4, -0.02)
	epsRequire(t, err == nil && !ok, "no event")
	_, _, err = TankEventTimeLin(&tank, 1, 5, 1)
	epsRequire(t, err != nil, "target outside")
}

func TestCurveTankEventTimeLin(t *testing.T) {
	curve := [][2]float64{{0, 0}, {2, 2}, {4, 8}}
	got, ok, err := CurveTankEventTimeLin(curve, 1, 4, 2)
	epsRequire(t, err == nil && ok && got == 3.5, "piecewise gap")
	_, _, err = CurveTankEventTimeLin(curve, 1, 9, 1)
	epsRequire(t, err != nil, "target outside")
}

func TestEventStepCuts(t *testing.T) {
	v, err := EventStep(10.0, 3.0, true)
	epsRequire(t, err == nil && v == 3, "cut")
	_, err = EventStep(0.0, 1, true)
	epsRequire(t, err != nil, "bad dt")
}

func TestEventStepRejectsBadEventTimes(t *testing.T) {
	for _, event := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := EventStep(10, event, true)
		var input *InvalidInputError
		epsRequire(t, errors.Is(err, ErrInvalidInput) && errors.As(err, &input) && input.Name == "event", "bad event must name event")
	}
}
