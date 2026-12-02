package fluidnetwork

import "testing"

func TestReynoldsDarcyFrictionFactorDarcyWeisbachLossColebrookFrictionFactorChurchillFrictionFactorHaalandFrictionFactorHazenWilliamsResistanceHazenWilliamsLossGgaSolve(t *testing.T) {
	hydraulicReplays[float64](t)
	hydraulicReplays[float32](t)
	_, err := Reynolds(num("NaN"), 0, 0)
	modelError(t, err, "q", "must be finite")
}
