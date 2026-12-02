package fluidnetwork

import (
	"math"
	"testing"
)

func TestTankStepProperties(t *testing.T) {
	value := tankResult[float64](t)
	tank := Tank[float64]{10, 2, .5, 5, 10}
	sawMin, sawMax := false, false
	for i := 0; i < 50; i++ {
		n := value(TankStep(&tank, 2, (float64(i)-24.5)*.2, 3600))
		if n < tank.MinLevel || n > tank.MaxLevel {
			t.Fatal(n)
		}
		sawMin = sawMin || n == tank.MinLevel
		sawMax = sawMax || n == tank.MaxLevel
	}
	if !sawMin || !sawMax {
		t.Fatal("both limits must be reached")
	}
	flat := Tank[float64]{10, 1, 1, 1, 1}
	for _, q := range []float64{-4, 0, 4} {
		n := value(TankStep(&flat, 1, q, 600))
		pumpTankClose(t, n, 1, 0)
	}
	for _, p := range [][3]float64{{0, 0, 12}, {.5, 2, 5}, {.5, 5, 5}} {
		c := Tank[float64]{10, p[1], p[0], p[2], 8}
		for _, dt := range []float64{1, 60, 3600} {
			n := value(TankStep(&c, p[1], 0, dt))
			pumpTankClose(t, n, p[1], 0)
		}
	}
	c := Tank[float64]{10, 5, 0, 10, 4}
	a := value(TankArea(&c))
	for _, p := range [][4]float64{{5, -.02, .02, .1}, {1e-5, -1e-6, 1e-6, 2e-6}} {
		for _, q := range p[1:] {
			for _, dt := range []float64{1, 10, 60} {
				n := value(TankStep(&c, p[0], q, dt))
				pumpTankClose(t, a*(n-p[0]), q*dt, 1e-12*math.Abs(q*dt))
			}
		}
	}
}

func TestPatternFactorRepeatsWithPeriod(t *testing.T) {
	value := tankResult[float64](t)
	f := []float64{1, 1.4, .6, .25}
	for i := 0; i < 10; i++ {
		time := float64(i) * 1800
		a := value(PatternFactor(f, 3600, time))
		b := value(PatternFactor(f, 3600, time+14400))
		pumpTankClose(t, a, b, 0)
	}
	a := value(PatternFactor(f, 3600, 0))
	pumpTankClose(t, a, 1, 0)
	a = value(PatternFactor([]float64{2}, 3600, 50000))
	pumpTankClose(t, a, 2, 0)
}

func TestTankF32AgreesWithF64(t *testing.T) {
	narrow, wide := tankAgreement[float32](t), tankAgreement[float64](t)
	for i, x := range narrow {
		pumpTankClose(t, float64(x), wide[i], 1e-5*wide[i])
	}
}

func tankAgreement[T Float](t *testing.T) [5]T {
	t.Helper()
	value := tankResult[T](t)
	c := Tank[T]{10, 2, .5, 5, 10}
	return [5]T{
		value(TankArea(&c)), value(TankVolume(&c, 2)),
		value(TankStep(&c, 2, .02, 60)), value(TankStep(&c, 2, 3, 3600)),
		value(PatternFactor([]T{1, 1.4, .6, .25}, .5, 1e6)),
	}
}

func TestCurveTankLevelVolumeProperties(t *testing.T) {
	tankCurveProperties[float64](t)
	tankCurveProperties[float32](t)
}

func tankCurveProperties[T Float](t *testing.T) {
	value := tankResult[T](t)
	t.Helper()
	for _, a := range []T{.3, 1, 17.3} {
		h := T(7.1)
		c := [][2]T{{0, 0}, {h, a * h}}
		for _, f := range []T{0, .1, .5, .9, 1} {
			level := f * h
			v := value(CurveTankVolume(c, level))
			back := value(CurveTankLevel(c, v))
			pumpTankClose(t, back, level, 4*epsilon[T]()*level)
		}
	}
	tiny, large := math.Ldexp(1, -1022), math.MaxFloat64
	if is32[T]() {
		tiny, large = math.Ldexp(1, -126), math.MaxFloat32
	}
	_, err := CurveTankVolume([][2]T{{0, 0}, {T(tiny), T(large)}}, T(tiny)*.5)
	if !errorMatches("NoValue", err) {
		t.Fatal(err)
	}
}

func TestCurveTankFillTimeStepMassBalance(t *testing.T) {
	tankTimeProperties[float64](t)
	tankTimeProperties[float32](t)
}

func tankTimeProperties[T Float](t *testing.T) {
	value := tankResult[T](t)
	t.Helper()
	cylinder := Tank[T]{0, 2, 0, 4, 2}
	a := value(TankArea(&cylinder))
	for _, c := range [][][2]T{{{0, 0}, {4, a * 4}}, {{.5, 1}, {1.7, 3}, {4, 9}}} {
		for _, h := range []T{c[0][0], 2, 4} {
			v := value(CurveTankVolume(c, h))
			unchanged := value(CurveTankStep(c, h, 0, 60))
			pumpTankClose(t, unchanged, h, 64*epsilon[T]()*h)
			for _, q := range []T{-.3, .02, 1} {
				time := value(CurveTankFillTime(c, h, q))
				end := c[0]
				if q > 0 {
					end = c[len(c)-1]
				}
				gap := abs(end[1] - v)
				pumpTankClose(t, time*abs(q), gap, 64*epsilon[T]()*gap)
				if time > 0 {
					n := value(CurveTankStep(c, h, q, time))
					pumpTankClose(t, n, end[0], 64*epsilon[T]()*max(end[0], 1))
				}
				if c[0][0] == 0 {
					time2 := value(TankFillTime(&cylinder, h, q))
					pumpTankClose(t, time, time2, 64*epsilon[T]()*time2)
					for _, dt := range []T{60, 3600} {
						n := value(CurveTankStep(c, h, q, dt))
						want := value(TankStep(&cylinder, h, q, dt))
						pumpTankClose(t, n, want, 64*epsilon[T]()*want)
					}
				}
			}
		}
	}
}

func tankResult[T Float](t *testing.T) func(T, error) T {
	t.Helper()
	return func(v T, err error) T { t.Helper(); pumpTankOK(t, err); return v }
}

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
		if err := checkTankCurve(c); err == nil {
			value := tankResult[T](t)
			for _, p := range c {
				pumpTankClose(t, value(CurveTankVolume(c, p[0])), p[1], 0)
				pumpTankClose(t, value(CurveTankLevel(c, p[1])), p[0], 0)
			}
		}
		if name == "curve_tank_volume" {
			v, err := CurveTankVolume(c, q[0])
			if err == nil {
				back := tankResult[T](t)(CurveTankLevel(c, v))
				for i := 1; i < len(c); i++ {
					if q[0] >= c[i-1][0] && q[0] <= c[i][0] {
						slope := (c[i][1] - c[i-1][1]) / (c[i][0] - c[i-1][0])
						pumpTankClose(t, back, q[0], 64*epsilon[T]()*(abs(q[0])+v/slope))
					}
				}
			}
			return v, err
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
