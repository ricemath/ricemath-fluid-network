package fluidnetwork

import (
	"math"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func epsModel[T Float](a []T) EpsModel[T] {
	g := groups(a, 10, ints(a[2], a[3], a[4], a[5], a[9]), []int{2, 1, 5, 7, 1})
	return EpsModel[T]{
		Junctions:  chunks(g[0], 2, func(v []T) Junction[T] { return Junction[T]{v[0], v[1]} }),
		Reservoirs: chunks(g[1], 1, func(v []T) FixedHead[T] { return FixedHead[T]{v[0]} }),
		Tanks:      chunks(g[2], 5, func(v []T) Tank[T] { return *decodedTank(v) }),
		Pipes: chunks(g[3], 7, func(v []T) Pipe[T] {
			return Pipe[T]{intOf(v[0]), intOf(v[1]), v[2], v[3], v[4], v[5], intOf(v[6]) != 0}
		}),
		Law: HazenWilliams[T](), Pattern: g[4], Steps: intOf(a[6]), HydraulicStep: a[7], PatternStep: a[8],
	}
}

func epsLengths[T Float](m *EpsModel[T]) [6]int {
	nj, nt, np := len(m.Junctions), len(m.Tanks), len(m.Pipes)
	return [6]int{WorkLen(nj, np), nj, len(m.Reservoirs) + nt, m.Steps * nj, m.Steps * np, (m.Steps + 1) * nt}
}

func epsStorage[T Float](n [6]int) (EpsBuffers[T], EpsResults[T]) {
	return EpsBuffers[T]{make([]T, n[0]), make([]Junction[T], n[1]), make([]FixedHead[T], n[2])},
		EpsResults[T]{make([]T, n[3]), make([]T, n[4]), make([]T, n[5])}
}

func runEps[T Float](m *EpsModel[T]) (EpsResults[T], error) {
	b, r := epsStorage[T](epsLengths(m))
	o := OptionsStandard[T]()
	return r, EpsRun(m, &o, b, r)
}

func replayEps[T Float](a []T) (T, error) {
	m := epsModel(a)
	r, err := runEps(&m)
	if err != nil {
		return 0, err
	}
	return [][]T{r.Heads, r.Flows, r.Levels}[intOf(a[0])][intOf(a[1])], nil
}

func TestEpsRunReplaysBothTypes(t *testing.T) {
	for _, r := range []report{replay(t, "eps_run", replayEps[float64]), replay(t, "eps_run", replayEps[float32])} {
		epsRequire(t, r.rows == 96 && r.errorRows == 2, "replay counts")
	}
}

func solvedEps(t *testing.T, f func(*EpsModel[float64], EpsResults[float64])) {
	t.Helper()
	records := rows[float64]()
	for index := range records {
		r := &records[index]
		if r.function != "eps_run" || r.errText != "" {
			continue
		}
		m := epsModel(r.args)
		out, err := runEps(&m)
		epsRequire(t, err == nil, err)
		f(&m, out)
	}
}

func TestEpsRunTankVolumesBalanceAndLevelsStayInLimits(t *testing.T) {
	balanced := 0
	solvedEps(t, func(m *EpsModel[float64], r EpsResults[float64]) {
		nt, np := len(m.Tanks), len(m.Pipes)
		for i, tank := range m.Tanks {
			node := len(m.Junctions) + len(m.Reservoirs) + i
			for s := 0; s <= m.Steps; s++ {
				level := r.Levels[s*nt+i]
				epsRequire(t, level >= tank.MinLevel && level <= tank.MaxLevel, "level outside limits")
				if s == m.Steps {
					continue
				}
				next := r.Levels[(s+1)*nt+i]
				if next <= tank.MinLevel || next >= tank.MaxLevel {
					continue
				}
				inflow := 0.0
				for k, p := range m.Pipes {
					q := r.Flows[s*np+k]
					if p.End == node {
						inflow += q
					}
					if p.Start == node {
						inflow -= q
					}
				}
				area := math.Pi * tank.Diameter * tank.Diameter / 4
				got, want := area*(next-level), inflow*m.HydraulicStep
				epsRequire(t, math.Abs(got-want) <= 1e-9*math.Abs(want), "tank volume balance")
				balanced++
			}
		}
	})
	epsRequire(t, balanced > 0, "no unclamped tank step")
}

func epsEqual(a, b []float64) bool {
	return slices.EqualFunc(a, b, func(x, y float64) bool { return math.Float64bits(x) == math.Float64bits(y) })
}

func TestEpsRunStepZeroIsOneGradientSolve(t *testing.T) {
	solvedEps(t, func(m *EpsModel[float64], r EpsResults[float64]) {
		js := append([]Junction[float64](nil), m.Junctions...)
		for i := range js {
			js[i].Demand *= m.Pattern[0]
		}
		fixed := append([]FixedHead[float64](nil), m.Reservoirs...)
		for _, tank := range m.Tanks {
			fixed = append(fixed, FixedHead[float64]{tank.Elevation + tank.InitLevel})
		}
		net := Network[float64]{js, fixed, m.Pipes}
		h, q := make([]float64, len(js)), make([]float64, len(m.Pipes))
		o := OptionsStandard[float64]()
		_, err := GgaSolve(&net, func(k int, x float64) ([2]float64, error) { return PipeLoss(m.Law, &m.Pipes[k], x) }, &o, make([]float64, WorkLen(len(h), len(q))), h, q)
		epsRequire(t, err == nil, err)
		epsRequire(t, epsEqual(r.Heads[:len(h)], h), "step zero heads differ")
		epsRequire(t, epsEqual(r.Flows[:len(q)], q), "step zero flows differ")
	})
}

func firstEpsModel(t *testing.T) (m EpsModel[float64]) {
	t.Helper()
	solvedEps(t, func(next *EpsModel[float64], _ EpsResults[float64]) { m = *next })
	return m
}

func TestEpsRunConstantPatternWithoutTanksRepeatsEachStep(t *testing.T) {
	m := firstEpsModel(t)
	for _, tank := range m.Tanks {
		m.Reservoirs = append(m.Reservoirs, FixedHead[float64]{tank.Elevation + tank.InitLevel})
	}
	m.Tanks = nil
	m.Pattern = []float64{1, 1, 1}
	m.Steps = 4
	r, err := runEps(&m)
	epsRequire(t, err == nil, err)
	for _, v := range [][]float64{r.Heads, r.Flows} {
		n := len(v) / m.Steps
		for s := 0; s < m.Steps; s++ {
			epsRequire(t, epsEqual(v[s*n:(s+1)*n], v[:n]), "constant pattern changes solution")
		}
	}
}

func checkEpsInvalid(t *testing.T, m *EpsModel[float64], o Options[float64], n [6]int, want string) {
	t.Helper()
	b, r := epsStorage[float64](n)
	err := EpsRun(m, &o, b, r)
	epsRequire(t, errorMatches("InvalidInput:"+want, err), want+": wrong error kind or input name")
}

func TestEpsRunWrongSlicesAndInputsAreNamed(t *testing.T) {
	good := firstEpsModel(t)
	o := OptionsStandard[float64]()
	for i, want := range []string{"work", "junctions", "fixed", "heads", "flows", "levels"} {
		n := epsLengths(&good)
		n[i]--
		checkEpsInvalid(t, &good, o, n, want)
	}
	m := good
	for _, c := range []struct {
		name   string
		change func()
	}{
		{"steps", func() { m.Steps = 0 }},
		{"pattern_step", func() { m.PatternStep = 0 }},
		{"hydraulic_step", func() { m.HydraulicStep = math.Inf(1) }},
		{"pattern", func() { m.Pattern = []float64{1, -1} }},
		{"pipes", func() { m.Pipes = nil }},
		{"fixed", func() { m.Reservoirs, m.Tanks = nil, nil }},
		{"junctions", func() { m.Junctions = []Junction[float64]{{math.NaN(), 0}} }},
		{"tanks", func() { m.Tanks = []Tank[float64]{{Diameter: -1}} }},
	} {
		c.change()
		checkEpsInvalid(t, &m, o, [6]int{}, c.name)
	}
	checkEpsInvalid(t, &good, Options[float64]{}, [6]int{}, "options")
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"reynolds": Reynolds[float64], "darcy_friction_factor": DarcyFrictionFactor[float64], "darcy_weisbach_loss": DarcyWeisbachLoss[float64],
		"colebrook_friction_factor": ColebrookFrictionFactor[float64], "churchill_friction_factor": ChurchillFrictionFactor[float64], "haaland_friction_factor": HaalandFrictionFactor[float64],
		"emitter_flow": EmitterFlow[float64], "pressure_demand": PressureDemand[float64], "eps_run": EpsRun[float64],
		"gga_solve": GgaSolve[float64], "hazen_williams_loss": HazenWilliamsLoss[float64], "hazen_williams_resistance": HazenWilliamsResistance[float64],
		"inp_counts": InpCounts, "inp_read": InpRead[float64], "flow_unit_factor": FlowUnitFactor[float64],
		"pipe_loss": PipeLoss[float64], "ldlt_solve": LdltSolve[float64], "manning_loss": ManningLoss[float64],
		"minor_loss": MinorLoss[float64], "work_len": WorkLen, "check_slices": CheckSlices[float64],
		"pump_curve_one_point": PumpCurveOnePoint[float64], "pump_curve_three_points": PumpCurveThreePoints[float64], "pump_gain": PumpGain[float64],
		"pump_flow_at_head": PumpFlowAtHead[float64], "tank_area": TankArea[float64], "tank_volume": TankVolume[float64],
		"tank_step": TankStep[float64], "pattern_factor": PatternFactor[float64], "curve_tank_volume": CurveTankVolume[float64],
		"curve_tank_level": CurveTankLevel[float64], "tank_fill_time": TankFillTime[float64], "curve_tank_fill_time": CurveTankFillTime[float64],
		"curve_tank_step": CurveTankStep[float64],
	}
	epsRequire(t, len(ports) == 34, "Go function count")
	goHas := map[string]bool{}
	for name := range ports {
		goHas[name] = true
	}
	seenPending := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"darcy", "demand", "eps", "gga", "headloss", "inp", "law", "linalg", "manning", "minor", "model", "pump", "tank"} {
		data := repoFile(t, "src/"+module+".rs")
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		if strings.Contains(source, "\nmod uncertain_u;") {
			source += "\n" + string(repoFile(t, "src/"+module+"/uncertain_u.rs"))
		}
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			if pendingGo[name] {
				seenPending[name] = true
				continue
			}
			port, ok := ports[name]
			epsRequire(t, ok && port != nil, "missing Go function: "+name)
			delete(ports, name)
		}
	}
	epsRequire(t, len(ports) == 0, "Go function map contains names absent from Rust")
	for name := range pendingGo {
		epsRequire(t, !goHas[name], "pendingGo name has a Go function: "+name)
		epsRequire(t, seenPending[name], "pendingGo name is not in Rust: "+name)
	}
}

// pendingGo lists the Rust functions for uncertain numbers (the _u and _propagate forms) that Go
// does not have yet. The Go row for uncertain numbers empties this list.
var pendingGo = map[string]bool{
	// Measured record forms: the Go forms come with their own task.
	"tank_area_u":                         true,
	"pump_curve_three_points_u":           true,
	"pipe_loss_u":                         true,
	"tank_volume_u":                       true,
	"tank_step_u":                         true,
	"tank_fill_time_u":                    true,
	"minor_loss_u":                        true,
	"minor_loss_propagate":                true,
	"pump_curve_one_point_u":              true,
	"pump_curve_one_point_propagate":      true,
	"pump_gain_u":                         true,
	"pump_gain_propagate":                 true,
	"pump_flow_at_head_u":                 true,
	"pump_flow_at_head_propagate":         true,
	"emitter_flow_u":                      true,
	"emitter_flow_propagate":              true,
	"pressure_demand_u":                   true,
	"pressure_demand_propagate":           true,
	"hazen_williams_resistance_u":         true,
	"hazen_williams_resistance_propagate": true,
	"hazen_williams_loss_u":               true,
	"hazen_williams_loss_propagate":       true,
	"manning_loss_u":                      true,
	"manning_loss_propagate":              true,
	"reynolds_u":                          true,
	"reynolds_propagate":                  true,
	"darcy_friction_factor_u":             true,
	"darcy_friction_factor_propagate":     true,
	"darcy_weisbach_loss_u":               true,
	"darcy_weisbach_loss_propagate":       true,
	"colebrook_friction_factor_u":         true,
	"colebrook_friction_factor_propagate": true,
	"churchill_friction_factor_u":         true,
	"churchill_friction_factor_propagate": true,
	"haaland_friction_factor_u":           true,
	"haaland_friction_factor_propagate":   true,
}

func epsRequire(t *testing.T, ok bool, message any) {
	t.Helper()
	if !ok {
		t.Fatal(message)
	}
}
