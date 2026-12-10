package fluidnetwork

import "testing"

func decodedTank[T Float](a []T) *Tank[T] { return &Tank[T]{a[0], a[1], a[2], a[3], a[4]} }

func decodedCurve[T Float](a []T) (curve [][2]T, rest []T) {
	n := intOf(a[0])
	return chunks(a[1:1+2*n], 2, func(p []T) [2]T { return [2]T{p[0], p[1]} }), a[1+2*n:]
}

func TestTankAreaTankVolumeTankStepPatternFactorCurveTankVolumeCurveTankLevelCurveTankFillTimeCurveTankStepReplays(t *testing.T) {
	tankReplays[float64](t)
	tankReplays[float32](t)
}

func tankReplays[T Float](t *testing.T) {
	t.Helper()
	calls := map[string]func([]T) (T, error){
		"tank_area":      func(a []T) (T, error) { return TankArea(decodedTank(a)) },
		"tank_volume":    func(a []T) (T, error) { return TankVolume(decodedTank(a), a[5]) },
		"tank_step":      func(a []T) (T, error) { return TankStep(decodedTank(a), a[5], a[6], a[7]) },
		"pattern_factor": func(a []T) (T, error) { n := intOf(a[0]); return PatternFactor(a[1:1+n], a[n+1], a[n+2]) },
	}
	for name, f := range calls {
		replay(t, name, f)
	}
	extraReplay(t, "tank_curve", 30, 6, func(name string, a []T) (T, error) {
		c, q := decodedCurve(a)
		if name == "curve_tank_volume" {
			return CurveTankVolume(c, q[0])
		}
		return CurveTankLevel(c, q[0])
	})
	extraReplay(t, "tank_time", 27, 6, func(name string, a []T) (T, error) {
		if name == "tank_fill_time" {
			return TankFillTime(decodedTank(a), a[5], a[6])
		}
		c, q := decodedCurve(a)
		if name == "curve_tank_fill_time" {
			return CurveTankFillTime(c, q[0], q[1])
		}
		return CurveTankStep(c, q[0], q[1], q[2])
	})
}
