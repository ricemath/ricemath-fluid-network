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

func epsFixtureModels(t *testing.T) []EpsModel[float64] {
	t.Helper()
	var out []EpsModel[float64]
	for _, r := range rows[float64]() {
		if r.function == "eps_run" && r.errText == "" {
			out = append(out, epsModel(r.args))
		}
	}
	epsRequire(t, len(out) > 0, "no eps rows")
	return out
}

func TestEpsRunCurveEulerMatchesCylinder(t *testing.T) {
	o := OptionsStandard[float64]()
	for _, m := range epsFixtureModels(t) {
		want, err := runEps(&m)
		epsRequire(t, err == nil, err)
		b, got := curveRunStorage(&m, 0)
		epsRequire(t, EpsRunCurveEuler(&m, linearCurves(&m), &o, b, got) == nil, "euler run")
		for i := range want.Levels {
			epsRequire(t, math.Abs(got.Levels[i]-want.Levels[i]) <= 1e-9*(1+math.Abs(want.Levels[i])), "level")
		}
		for i := range want.Flows {
			epsRequire(t, got.Flows[i] == want.Flows[i], "flow")
		}
	}
}

func TestEpsRunCurveTrapFirstSolveAndLimits(t *testing.T) {
	o := OptionsStandard[float64]()
	for _, m := range epsFixtureModels(t) {
		curves := linearCurves(&m)
		b, euler := curveRunStorage(&m, 0)
		epsRequire(t, EpsRunCurveEuler(&m, curves, &o, b, euler) == nil, "euler run")
		b, trap := curveRunStorage(&m, len(m.Junctions)+len(m.Pipes))
		epsRequire(t, EpsRunCurveTrap(&m, curves, &o, b, trap) == nil, "trap run")
		np := len(m.Pipes)
		for i := 0; i < np; i++ {
			epsRequire(t, trap.Flows[i] == euler.Flows[i], "first solve flows")
		}
		nt := len(m.Tanks)
		for i, level := range trap.Levels {
			tank := m.Tanks[i%nt]
			epsRequire(t, level >= tank.MinLevel && level <= tank.MaxLevel, "level limits")
		}
	}
}

func TestEpsRunCurveErrors(t *testing.T) {
	o := OptionsStandard[float64]()
	for _, m := range epsFixtureModels(t) {
		if len(m.Tanks) == 0 {
			continue
		}
		b, r := curveRunStorage(&m, 0)
		for _, curves := range [][][][2]float64{nil, {{{0, 0}}}, {{{0, 0}, {m.Tanks[0].MaxLevel / 2, 1}}}} {
			err := EpsRunCurveEuler(&m, curves, &o, b, r)
			if len(m.Tanks) == 1 && len(curves) == 0 {
				epsRequire(t, err != nil, "missing curves")
			}
			if len(curves) == 1 {
				epsRequire(t, err != nil, "bad curve")
			}
		}
		epsRequire(t, EpsRunCurveTrap(&m, linearCurves(&m), &o, b, r) != nil, "short work buffer")
		return
	}
	t.Fatal("no tank model")
}
