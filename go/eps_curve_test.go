package fluidnetwork

import (
	"math"
	"testing"
)

// linearCurves gives each tank the curve of its own cylinder, so curve and cylinder runs must agree.
func linearCurves(m *EpsModel[float64]) [][][2]float64 {
	curves := make([][][2]float64, len(m.Tanks))
	for i, t := range m.Tanks {
		a, _ := TankArea(&t)
		curves[i] = [][2]float64{{0, 0}, {t.MaxLevel, a * t.MaxLevel}}
	}
	return curves
}

func curveRunStorage(m *EpsModel[float64], extra int) (EpsBuffers[float64], EpsResults[float64]) {
	n := epsLengths(m)
	n[0] += extra
	return epsStorage[float64](n)
}

func TestEpsRunCurveMatchesCylinder(t *testing.T) {
	o := OptionsStandard[float64]()
	seen := 0
	for _, r := range rows[float64]() {
		if r.function != "eps_run" || r.errText != "" {
			continue
		}
		m := epsModel(r.args)
		seen++
		want, err := runEps(&m)
		epsRequire(t, err == nil, err)
		curves := linearCurves(&m)
		b, got := curveRunStorage(&m, 0)
		epsRequire(t, EpsRunCurveEuler(&m, curves, &o, b, got) == nil, "euler run")
		for i := range want.Levels {
			epsRequire(t, math.Abs(got.Levels[i]-want.Levels[i]) <= 1e-9*(1+math.Abs(want.Levels[i])), "level")
		}
		b, trap := curveRunStorage(&m, len(m.Junctions)+len(m.Pipes))
		epsRequire(t, EpsRunCurveTrap(&m, curves, &o, b, trap) == nil, "trap run")
		for i := range m.Pipes {
			epsRequire(t, trap.Flows[i] == want.Flows[i], "first solve flows")
		}
		if len(m.Tanks) > 0 {
			b, short := curveRunStorage(&m, 0)
			epsRequire(t, EpsRunCurveTrap(&m, curves, &o, b, short) != nil, "short work buffer")
			epsRequire(t, EpsRunCurveEuler(&m, curves[:0], &o, b, short) != nil, "missing curves")
		}
	}
	epsRequire(t, seen > 0, "no eps rows")
}
