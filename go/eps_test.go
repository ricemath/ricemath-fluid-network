package fluidnetwork

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

func epsModel[T Float](d epsData[T]) EpsModel[T] {
	m := EpsModel[T]{
		Law: HazenWilliams[T](), Pattern: d.pattern,
		PatternStep: d.patternStep, HydraulicStep: d.hydraulicStep, Steps: d.steps,
	}
	for _, j := range d.junctions {
		m.Junctions = append(m.Junctions, Junction[T]{j.elevation, j.demand})
	}
	for _, r := range d.reservoirs {
		m.Reservoirs = append(m.Reservoirs, FixedHead[T]{r})
	}
	for _, v := range d.tanks {
		m.Tanks = append(m.Tanks, Tank[T]{v.elevation, v.initLevel, v.minLevel, v.maxLevel, v.diameter})
	}
	for _, p := range d.pipes {
		m.Pipes = append(m.Pipes, Pipe[T]{p.start, p.end, p.length, p.diameter, p.roughness, p.minorLoss, p.open})
	}
	return m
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
	d := eps(a)
	m := epsModel(d)
	r, err := runEps(&m)
	if err != nil {
		return 0, err
	}
	return [][]T{r.Heads, r.Flows, r.Levels}[d.kind][d.index], nil
}

func TestEpsRunReplaysBothTypes(t *testing.T) {
	for _, r := range []report{replay(t, "eps_run", replayEps[float64]), replay(t, "eps_run", replayEps[float32])} {
		if r.rows != 96 || r.errorRows != 2 {
			t.Fatalf("replay counts: %+v", r)
		}
	}
}

func solvedEps(t *testing.T, f func(*EpsModel[float64], EpsResults[float64])) {
	t.Helper()
	for _, r := range rows[float64]() {
		if r.function != "eps_run" || r.errText != "" {
			continue
		}
		m := epsModel(eps(r.args))
		out, err := runEps(&m)
		if err != nil {
			t.Fatal(err)
		}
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
				if level < tank.MinLevel || level > tank.MaxLevel {
					t.Fatal("level outside limits", level)
				}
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
				if math.Abs(got-want) > 1e-9*math.Abs(want) {
					t.Fatalf("balance: %g != %g", got, want)
				}
				balanced++
			}
		}
	})
	if balanced == 0 {
		t.Fatal("no unclamped tank step")
	}
}

func epsBits(v []float64) []uint64 {
	out := make([]uint64, len(v))
	for i, x := range v {
		out[i] = math.Float64bits(x)
	}
	return out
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
		if err != nil {
			t.Fatal(err)
		}
		if !reflect.DeepEqual(epsBits(r.Heads[:len(h)]), epsBits(h)) || !reflect.DeepEqual(epsBits(r.Flows[:len(q)]), epsBits(q)) {
			t.Fatal("step zero differs from GgaSolve")
		}
	})
}

func firstEpsModel(t *testing.T) EpsModel[float64] {
	t.Helper()
	for _, r := range rows[float64]() {
		if r.function == "eps_run" && r.errText == "" {
			return epsModel(eps(r.args))
		}
	}
	t.Fatal("no valid EPS fixture")
	return EpsModel[float64]{}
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
	if err != nil {
		t.Fatal(err)
	}
	for _, v := range [][]float64{r.Heads, r.Flows} {
		n := len(v) / m.Steps
		for s := 0; s < m.Steps; s++ {
			if !reflect.DeepEqual(epsBits(v[s*n:(s+1)*n]), epsBits(v[:n])) {
				t.Fatal("constant pattern changes solution")
			}
		}
	}
}

func checkEpsInvalid(t *testing.T, m *EpsModel[float64], o Options[float64], n [6]int, want string) {
	t.Helper()
	b, r := epsStorage[float64](n)
	err := EpsRun(m, &o, b, r)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != want {
		t.Fatalf("want InvalidInput:%s, got %v", want, err)
	}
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
	m.Steps = 0
	checkEpsInvalid(t, &m, o, [6]int{}, "steps")
	m.PatternStep = 0
	checkEpsInvalid(t, &m, o, [6]int{}, "pattern_step")
	m.HydraulicStep = math.Inf(1)
	checkEpsInvalid(t, &m, o, [6]int{}, "hydraulic_step")
	m.Pattern = []float64{1, -1}
	checkEpsInvalid(t, &m, o, [6]int{}, "pattern")
	m.Pipes = nil
	checkEpsInvalid(t, &m, o, [6]int{}, "pipes")
	m.Reservoirs, m.Tanks = nil, nil
	checkEpsInvalid(t, &m, o, [6]int{}, "fixed")
	m.Junctions = []Junction[float64]{{math.NaN(), 0}}
	checkEpsInvalid(t, &m, o, [6]int{}, "junctions")
	m.Tanks = []Tank[float64]{{Diameter: -1}}
	checkEpsInvalid(t, &m, o, [6]int{}, "tanks")
	checkEpsInvalid(t, &good, Options[float64]{}, [6]int{}, "options")
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"reynolds": Reynolds[float64], "darcy_friction_factor": DarcyFrictionFactor[float64],
		"darcy_weisbach_loss": DarcyWeisbachLoss[float64], "colebrook_friction_factor": ColebrookFrictionFactor[float64],
		"churchill_friction_factor": ChurchillFrictionFactor[float64], "haaland_friction_factor": HaalandFrictionFactor[float64],
		"emitter_flow": EmitterFlow[float64], "pressure_demand": PressureDemand[float64], "eps_run": EpsRun[float64],
		"gga_solve": GgaSolve[float64], "hazen_williams_loss": HazenWilliamsLoss[float64],
		"hazen_williams_resistance": HazenWilliamsResistance[float64], "inp_counts": InpCounts,
		"inp_read": InpRead[float64], "flow_unit_factor": FlowUnitFactor[float64], "pipe_loss": PipeLoss[float64],
		"ldlt_solve": LdltSolve[float64], "manning_loss": ManningLoss[float64], "minor_loss": MinorLoss[float64],
		"work_len": WorkLen, "check_slices": CheckSlices[float64], "pump_curve_one_point": PumpCurveOnePoint[float64],
		"pump_curve_three_points": PumpCurveThreePoints[float64], "pump_gain": PumpGain[float64],
		"pump_flow_at_head": PumpFlowAtHead[float64], "tank_area": TankArea[float64], "tank_volume": TankVolume[float64],
		"tank_step": TankStep[float64], "pattern_factor": PatternFactor[float64], "curve_tank_volume": CurveTankVolume[float64],
		"curve_tank_level": CurveTankLevel[float64], "tank_fill_time": TankFillTime[float64],
		"curve_tank_fill_time": CurveTankFillTime[float64], "curve_tank_step": CurveTankStep[float64],
	}
	found := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"darcy", "demand", "eps", "gga", "headloss", "inp", "law", "linalg", "manning", "minor", "model", "pump", "tank"} {
		data, err := os.ReadFile(filepath.Clean(filepath.Join("..", "src", module+".rs")))
		if err != nil {
			t.Fatal(err)
		}
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			found[name] = true
			port, ok := ports[name]
			if !ok || port == nil || reflect.TypeOf(port).Kind() != reflect.Func {
				t.Errorf("missing Go function for %s", name)
			}
		}
	}
	for name := range ports {
		if !found[name] {
			t.Errorf("map has no Rust function: %s", name)
		}
	}
	if len(found) != 34 {
		t.Errorf("Rust function count: got %d, want 34", len(found))
	}
}

func TestEpsRunInvalidModelEdgeCases(t *testing.T) {
	cases := []struct {
		title, name string
		change      func(*EpsModel[float64])
	}{
		{"empty pattern", "pattern", func(m *EpsModel[float64]) { m.Pattern = nil }},
		{"NaN pattern", "pattern", func(m *EpsModel[float64]) { m.Pattern = []float64{math.NaN()} }},
		{"infinite pattern", "pattern", func(m *EpsModel[float64]) { m.Pattern = []float64{math.Inf(1)} }},
		{"zero hydraulic step", "hydraulic_step", func(m *EpsModel[float64]) { m.HydraulicStep = 0 }},
		{"NaN pattern step", "pattern_step", func(m *EpsModel[float64]) { m.PatternStep = math.NaN() }},
		{"negative steps", "steps", func(m *EpsModel[float64]) { m.Steps = -1 }},
		{"infinite demand", "junctions", func(m *EpsModel[float64]) { m.Junctions[0].Demand = math.Inf(1) }},
		{"NaN reservoir", "fixed", func(m *EpsModel[float64]) { m.Reservoirs = []FixedHead[float64]{{math.NaN()}} }},
		{"overflow tank head", "fixed", func(m *EpsModel[float64]) {
			m.Tanks = []Tank[float64]{{math.MaxFloat64, math.MaxFloat64, 0, math.MaxFloat64, 1}}
		}},
		{"negative pipe node", "pipes", func(m *EpsModel[float64]) { m.Pipes[0].Start = -1 }},
		{"pipe node outside network", "pipes", func(m *EpsModel[float64]) { m.Pipes[0].End = 1000000 }},
		{"self pipe", "pipes", func(m *EpsModel[float64]) { m.Pipes[0].End = m.Pipes[0].Start }},
		{"zero pipe length", "pipes", func(m *EpsModel[float64]) { m.Pipes[0].Length = 0 }},
		{"NaN pipe diameter", "pipes", func(m *EpsModel[float64]) { m.Pipes[0].Diameter = math.NaN() }},
		{"negative minor loss", "pipes", func(m *EpsModel[float64]) { m.Pipes[0].MinorLoss = -1 }},
	}
	for _, c := range cases {
		t.Run(c.title, func(t *testing.T) {
			m := firstEpsModel(t)
			c.change(&m)
			checkEpsInvalid(t, &m, OptionsStandard[float64](), [6]int{}, c.name)
		})
	}
}

func TestEpsBuffersAndEpsResultsLengths(t *testing.T) {
	m := firstEpsModel(t)
	for i, name := range []string{"work", "junctions", "fixed", "heads", "flows", "levels"} {
		n := epsLengths(&m)
		n[i]++
		if i != 0 {
			checkEpsInvalid(t, &m, OptionsStandard[float64](), n, name)
			continue
		}
		b, r := epsStorage[float64](n)
		b.Work[len(b.Work)-1] = 123
		o := OptionsStandard[float64]()
		if err := EpsRun(&m, &o, b, r); err != nil {
			t.Fatal(err)
		}
		if b.Work[len(b.Work)-1] != 123 {
			t.Fatal("extra scratch storage modified")
		}
	}
	m.Steps = int(^uint(0) >> 1)
	b, r := epsStorage[float64](epsLengthsForOneStep(&m))
	o := OptionsStandard[float64]()
	var in *InvalidInputError
	if err := EpsRun(&m, &o, b, r); !errors.As(err, &in) || in.Name != "heads" {
		t.Fatalf("oversized result count: %v", err)
	}
}

func epsLengthsForOneStep(m *EpsModel[float64]) [6]int {
	one := *m
	one.Steps = 1
	return epsLengths(&one)
}

func TestEpsRunPropagatesSolveAndArithmeticErrors(t *testing.T) {
	base := func() EpsModel[float64] {
		return EpsModel[float64]{
			Junctions: []Junction[float64]{{0, 0}}, Reservoirs: []FixedHead[float64]{{10}},
			Pipes: []Pipe[float64]{{1, 0, 100, 0.3, 120, 0, true}}, Law: HazenWilliams[float64](),
			Pattern: []float64{1}, PatternStep: 1, HydraulicStep: 1, Steps: 3,
		}
	}
	cases := []struct {
		name   string
		change func(*EpsModel[float64], *Options[float64])
		want   error
	}{
		{"singular", func(m *EpsModel[float64], _ *Options[float64]) { m.Pipes[0].Open = false }, ErrSingular},
		{"iteration limit", func(_ *EpsModel[float64], o *Options[float64]) { o.MaxIterations = 1 }, ErrNoConvergence},
		{"law", func(m *EpsModel[float64], _ *Options[float64]) { m.Law = DarcyWeisbach(0.0) }, ErrInvalidInput},
		{"scaled demand", func(m *EpsModel[float64], _ *Options[float64]) {
			m.Junctions[0].Demand = math.MaxFloat64
			m.Pattern[0] = 2
		}, ErrNoValue},
		{"time", func(m *EpsModel[float64], _ *Options[float64]) {
			m.HydraulicStep = math.MaxFloat64
			m.PatternStep = math.MaxFloat64
		}, ErrNoValue},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			m, o := base(), OptionsStandard[float64]()
			c.change(&m, &o)
			b, r := epsStorage[float64](epsLengths(&m))
			err := EpsRun(&m, &o, b, r)
			if !errors.Is(err, c.want) {
				t.Fatalf("want %v, got %v", c.want, err)
			}
			if c.name == "law" {
				var in *InvalidInputError
				if !errors.As(err, &in) || in.Name != "law" {
					t.Fatal("lost law input name", err)
				}
			}
		})
	}
}
