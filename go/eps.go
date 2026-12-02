package fluidnetwork

// EpsModel describes fixed-step hydraulics: demand = base * pattern(time),
// tank head = elevation + level. Lengths and heads are in m, flows in m^3/s,
// times in s. EpsRun validates tanks, network, pattern, time steps and Steps.
// Junction nodes precede reservoirs, then tanks. The model must be non-nil.
type EpsModel[T Float] struct {
	Junctions                  []Junction[T]
	Reservoirs                 []FixedHead[T]
	Tanks                      []Tank[T]
	Pipes                      []Pipe[T]
	Law                        Law[T]
	Pattern                    []T
	PatternStep, HydraulicStep T
	Steps                      int
}

// EpsBuffers holds scratch storage: Work has at least WorkLen(nj,np) values,
// Junctions has nj entries (m, m^3/s), Fixed has nr+nt heads (m).
// EpsRun returns InvalidInputError for wrong lengths, before writing storage.
// The work formula is nj*(nj+1)+2*np; contents may be partial after errors.
type EpsBuffers[T Float] struct {
	Work      []T
	Junctions []Junction[T]
	Fixed     []FixedHead[T]
}

// EpsResults holds row-major Heads (Steps*nj, m), Flows (Steps*np, m^3/s),
// and Levels ((Steps+1)*nt, m), indexed by step*count+item. Levels records
// levelNext = clamp(level + inflow*dt/area), including initial and final rows.
// EpsRun returns InvalidInputError for wrong lengths; errors may leave partial results.
type EpsResults[T Float] struct{ Heads, Flows, Levels []T }

func checkEpsNetwork[T Float](m *EpsModel[T]) error {
	for _, j := range m.Junctions {
		if !isFinite(j.Elevation) || !isFinite(j.Demand) {
			return &InvalidInputError{"junctions", "elevation and demand must be finite"}
		}
	}
	const fixedReason = "needs a node, each with a finite head"
	if len(m.Reservoirs)+len(m.Tanks) == 0 {
		return &InvalidInputError{"fixed", fixedReason}
	}
	for _, r := range m.Reservoirs {
		if !isFinite(r.Head) {
			return &InvalidInputError{"fixed", fixedReason}
		}
	}
	for _, t := range m.Tanks {
		if !isFinite(T(t.Elevation + t.InitLevel)) {
			return &InvalidInputError{"fixed", fixedReason}
		}
	}
	const pipeReason = "needs a pipe, each with valid fields"
	if len(m.Pipes) == 0 {
		return &InvalidInputError{"pipes", pipeReason}
	}
	nodes := len(m.Junctions) + len(m.Reservoirs) + len(m.Tanks)
	for _, p := range m.Pipes {
		if !validModelPipe(p, nodes) {
			return &InvalidInputError{"pipes", pipeReason}
		}
	}
	return nil
}

func checkEpsModel[T Float](m *EpsModel[T], o *Options[T]) error {
	for _, t := range m.Tanks {
		if t.Check() != nil {
			return &InvalidInputError{"tanks", "each tank must pass Tank::check"}
		}
	}
	if err := checkEpsNetwork(m); err != nil {
		return err
	}
	const patternReason = "needs values, finite and not below 0"
	if len(m.Pattern) == 0 {
		return &InvalidInputError{"pattern", patternReason}
	}
	for _, f := range m.Pattern {
		if checkNonNegative("pattern", f) != nil {
			return &InvalidInputError{"pattern", patternReason}
		}
	}
	if err := checkPositive("hydraulic_step", m.HydraulicStep); err != nil {
		return err
	}
	if err := checkPositive("pattern_step", m.PatternStep); err != nil {
		return err
	}
	if m.Steps < 1 {
		return &InvalidInputError{"steps", "must be at least 1"}
	}
	return o.Check()
}

func epsProductFits(actual, rows, width int) bool {
	maxInt := int(^uint(0) >> 1)
	return rows >= 0 && width >= 0 && (width == 0 || rows <= maxInt/width) && actual == rows*width
}

func checkEpsLengths[T Float](m *EpsModel[T], b EpsBuffers[T], r EpsResults[T]) error {
	nj, nt, np := len(m.Junctions), len(m.Tanks), len(m.Pipes)
	fits := []struct {
		name string
		ok   bool
	}{
		{"work", len(b.Work) >= WorkLen(nj, np)},
		{"junctions", len(b.Junctions) == nj},
		{"fixed", len(b.Fixed) == len(m.Reservoirs)+nt},
		{"heads", epsProductFits(len(r.Heads), m.Steps, nj)},
		{"flows", epsProductFits(len(r.Flows), m.Steps, np)},
		{"levels", m.Steps < int(^uint(0)>>1) && epsProductFits(len(r.Levels), m.Steps+1, nt)},
	}
	for _, fit := range fits {
		if !fit.ok {
			return &InvalidInputError{fit.name, "wrong length"}
		}
	}
	return nil
}

func prepareEpsStep[T Float](m *EpsModel[T], b EpsBuffers[T], level []T, counter T) error {
	time, err := scalarValue(m.HydraulicStep * counter)
	if err != nil {
		return err
	}
	factor, err := PatternFactor(m.Pattern, m.PatternStep, time)
	if err != nil {
		return err
	}
	for i, base := range m.Junctions {
		demand, err := scalarValue(base.Demand * factor)
		if err != nil {
			return err
		}
		b.Junctions[i] = Junction[T]{base.Elevation, demand}
	}
	for i := range b.Fixed {
		var head T
		if i < len(m.Reservoirs) {
			head = m.Reservoirs[i].Head
		} else {
			k := i - len(m.Reservoirs)
			head = m.Tanks[k].Elevation + level[k]
		}
		head, err = scalarValue(head)
		if err != nil {
			return err
		}
		b.Fixed[i] = FixedHead[T]{head}
	}
	return nil
}

func advanceEpsTanks[T Float](m *EpsModel[T], old, next, flows []T) error {
	for i := range m.Tanks {
		node := len(m.Junctions) + len(m.Reservoirs) + i
		inflow := T(0)
		for k, p := range m.Pipes {
			if p.End == node {
				inflow += flows[k]
			}
			if p.Start == node {
				inflow -= flows[k]
			}
		}
		inflow, err := scalarValue(inflow)
		if err != nil {
			return err
		}
		next[i], err = TankStep(&m.Tanks[i], old[i], inflow, m.HydraulicStep)
		if err != nil {
			return err
		}
	}
	return nil
}

// EpsRun solves demands = base*pattern(dt*counter) at each fixed hydraulic step,
// then advances tank level = clamp(level+inflow*dt/(pi*d^2/4),min,max).
// SI units: heads and levels m, flows m^3/s, time s. Model and options must be
// non-nil. Storage sizes and row order are described by EpsBuffers and EpsResults.
// InvalidInputError checks tanks, junctions, fixed, pipes, pattern,
// hydraulic_step, pattern_step, steps, options, then work, junctions, fixed,
// heads, flows, levels in order. Solver and law errors return unchanged;
// NoValueError reports nonfinite time, scaled demand, tank head or inflow.
// Buffers and results can hold partial values after an error.
func EpsRun[T Float](model *EpsModel[T], options *Options[T], buffers EpsBuffers[T], results EpsResults[T]) error {
	if err := checkEpsModel(model, options); err != nil {
		return err
	}
	if err := checkEpsLengths(model, buffers, results); err != nil {
		return err
	}
	nj, nt, np := len(model.Junctions), len(model.Tanks), len(model.Pipes)
	for i, tank := range model.Tanks {
		results.Levels[i] = tank.InitLevel
	}
	counter := T(0)
	for s := 0; s < model.Steps; s++ {
		level, next := results.Levels[s*nt:(s+1)*nt], results.Levels[(s+1)*nt:(s+2)*nt]
		if err := prepareEpsStep(model, buffers, level, counter); err != nil {
			return err
		}
		net := Network[T]{buffers.Junctions, buffers.Fixed, model.Pipes}
		heads, flows := results.Heads[s*nj:(s+1)*nj], results.Flows[s*np:(s+1)*np]
		loss := func(k int, q T) ([2]T, error) { return PipeLoss(model.Law, &model.Pipes[k], q) }
		if _, err := GgaSolve(&net, loss, options, buffers.Work, heads, flows); err != nil {
			return err
		}
		if err := advanceEpsTanks(model, level, next, flows); err != nil {
			return err
		}
		counter += 1
	}
	return nil
}
