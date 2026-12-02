package fluidnetwork

import "testing"

func decodedTank[T Float](a []T) *Tank[T] { return &Tank[T]{a[0], a[1], a[2], a[3], a[4]} }

func TestTankAreaVolumeStepPatternFactorReplays(t *testing.T) {
	tankReplays[float64](t)
	tankReplays[float32](t)
}

func tankReplays[T Float](t *testing.T) {
	t.Helper()
	cases := []struct {
		name            string
		rows, errors, x int
		call            func([]T) (T, error)
	}{
		{"tank_area", 8, 5, 3, func(a []T) (T, error) { return TankArea(decodedTank(a)) }},
		{"tank_volume", 9, 1, 0, func(a []T) (T, error) { return TankVolume(decodedTank(a), a[5]) }},
		{"tank_step", 122, 2, 0, func(a []T) (T, error) { return TankStep(decodedTank(a), a[5], a[6], a[7]) }},
		{"pattern_factor", 29, 4, 0, func(a []T) (T, error) { n := intOf(a[0]); return PatternFactor(a[1:1+n], a[n+1], a[n+2]) }},
	}
	for _, c := range cases {
		r := replay(t, c.name, c.call)
		if r.rows != c.rows || r.errorRows != c.errors || r.xRows != c.x {
			t.Fatal(c.name, r)
		}
	}
}

func decodedCurve[T Float](a []T) ([][2]T, []T) {
	n := intOf(a[0])
	curve := make([][2]T, n)
	for i := range curve {
		curve[i] = [2]T{a[1+2*i], a[2+2*i]}
	}
	return curve, a[1+2*n:]
}

func TestCurveTankVolumeLevelReplays(t *testing.T) {
	tankCurveReplay[float64](t)
	tankCurveReplay[float32](t)
}

func tankCurveReplay[T Float](t *testing.T) {
	t.Helper()
	extraReplay(t, "tank_curve", 30, 6, func(name string, a []T) (T, error) {
		c, q := decodedCurve(a)
		if name == "curve_tank_volume" {
			return CurveTankVolume(c, q[0])
		}
		return CurveTankLevel(c, q[0])
	})
}

func TestCurveTankFillTimeStepReplays(t *testing.T) {
	tankTimeReplay[float64](t)
	tankTimeReplay[float32](t)
}

func tankTimeReplay[T Float](t *testing.T) {
	t.Helper()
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
