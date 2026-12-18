package fluidnetwork

// EpsModel describes demand = base*pattern(time), tank head = elevation+level.
// SI: m, m^3/s, s. Nodes: junctions, reservoirs, tanks. EpsRun validates inputs.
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
// WorkLen = nj*(nj+1)+2*np. EpsRun returns InvalidInputError for wrong lengths.
type EpsBuffers[T Float] struct {
	Work      []T
	Junctions []Junction[T]
	Fixed     []FixedHead[T]
}

// EpsResults holds row-major Heads (Steps*nj, m), Flows (Steps*np, m^3/s),
// Levels ((Steps+1)*nt, m): levelNext = clamp(level+inflow*dt/area).
// Index = step*count+item. EpsRun returns InvalidInputError for wrong lengths.
type EpsResults[T Float] struct{ Heads, Flows, Levels []T }

func checkEpsModel[T Float](m *EpsModel[T], o *Options[T]) error {
	for _, t := range m.Tanks {
		if t.Check() != nil {
			return &InvalidInputError{"tanks", "each tank must pass Tank::check"}
		}
	}
	fixed := append([]FixedHead[T](nil), m.Reservoirs...)
	for _, t := range m.Tanks {
		fixed = append(fixed, FixedHead[T]{t.Elevation + t.InitLevel})
	}
	if err := (Network[T]{m.Junctions, fixed, m.Pipes}).Check(); err != nil {
		return err
	}
	if _, err := PatternFactor(m.Pattern, 1, 0); err != nil {
		return &InvalidInputError{"pattern", "needs values, finite and not below 0"}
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
	names := []string{"work", "junctions", "fixed", "heads", "flows", "levels"}
	fits := []bool{
		len(b.Work) >= WorkLen(nj, np),
		len(b.Junctions) == nj,
		len(b.Fixed) == len(m.Reservoirs)+nt,
		epsProductFits(len(r.Heads), m.Steps, nj),
		epsProductFits(len(r.Flows), m.Steps, np),
		m.Steps < int(^uint(0)>>1) && epsProductFits(len(r.Levels), m.Steps+1, nt),
	}
	for i, fit := range fits {
		if !fit {
			return &InvalidInputError{names[i], "wrong length"}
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
	copy(b.Fixed, m.Reservoirs)
	for i, tank := range m.Tanks {
		head, err := scalarValue(tank.Elevation + level[i])
		if err != nil {
			return err
		}
		b.Fixed[len(m.Reservoirs)+i] = FixedHead[T]{head}
	}
	return nil
}

func epsNetInflow[T Float](m *EpsModel[T], flows []T, i int) (T, error) {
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
	return scalarValue(inflow)
}

// epsLevelStep moves one tank: cylindrical when curve is empty, else by its curve within the level limits.
func epsLevelStep[T Float](tank *Tank[T], curve [][2]T, level, inflow, dt T) (T, error) {
	if len(curve) == 0 {
		return TankStep(tank, level, inflow, dt)
	}
	next, err := CurveTankStep(curve, level, inflow, dt)
	if err != nil {
		return 0, err
	}
	return clampLevel(next, tank.MinLevel, tank.MaxLevel), nil
}

// advanceEpsTanks writes next from old; a non-nil endFlows gives the trapezoidal mean inflow.
func advanceEpsTanks[T Float](m *EpsModel[T], curves [][][2]T, old, next, flows, endFlows []T) error {
	for i := range m.Tanks {
		inflow, err := epsNetInflow(m, flows, i)
		if err != nil {
			return err
		}
		if endFlows != nil {
			end, endErr := epsNetInflow(m, endFlows, i)
			if endErr != nil {
				return endErr
			}
			inflow = T(0.5*inflow) + T(0.5*end)
		}
		curve := [][2]T(nil)
		if i < len(curves) {
			curve = curves[i]
		}
		next[i], err = epsLevelStep(&m.Tanks[i], curve, old[i], inflow, m.HydraulicStep)
		if err != nil {
			return err
		}
	}
	return nil
}

func checkEpsCurves[T Float](tanks []Tank[T], curves [][][2]T) error {
	fits := len(curves) == len(tanks)
	for i := 0; fits && i < len(tanks); i++ {
		if len(curves[i]) == 0 {
			continue
		}
		_, lo := CurveTankVolume(curves[i], tanks[i].MinLevel)
		_, hi := CurveTankVolume(curves[i], tanks[i].MaxLevel)
		fits = lo == nil && hi == nil
	}
	if !fits {
		return &InvalidInputError{"curves", "needs one per tank, empty or valid over its level limits"}
	}
	return nil
}

func epsSolveAt[T Float](m *EpsModel[T], o *Options[T], b EpsBuffers[T], level, work, heads, flows []T, counter T) error {
	if err := prepareEpsStep(m, b, level, counter); err != nil {
		return err
	}
	net := Network[T]{b.Junctions, b.Fixed, m.Pipes}
	loss := func(k int, q T) ([2]T, error) { return PipeLoss(m.Law, &m.Pipes[k], q) }
	_, err := GgaSolve(&net, loss, o, work, heads, flows)
	return err
}

// EpsRun solves demands = base*pattern(dt*counter) at each fixed hydraulic step,
// then advances tank level = clamp(level+inflow*dt/(pi*d^2/4),min,max).
// SI: m, m^3/s, s. Model and options must be non-nil. See EpsBuffers, EpsResults.
// InvalidInputError checks tanks, junctions, fixed, pipes, pattern,
// hydraulic_step, pattern_step, steps, options, then work, junctions, fixed,
// heads, flows, levels in order. Solver and law errors return unchanged;
// NoValueError reports nonfinite time, scaled demand, tank head or inflow.
// Buffers and results can hold partial values after an error.
func EpsRun[T Float](model *EpsModel[T], options *Options[T], buffers EpsBuffers[T], results EpsResults[T]) error {
	return epsRunCore(model, nil, options, buffers, results, false)
}

func epsRunCore[T Float](model *EpsModel[T], curves [][][2]T, options *Options[T], buffers EpsBuffers[T], results EpsResults[T], trap bool) error {
	if err := firstError(checkEpsModel(model, options), checkEpsLengths(model, buffers, results)); err != nil {
		return err
	}
	nj, nt, np := len(model.Junctions), len(model.Tanks), len(model.Pipes)
	split := WorkLen(nj, np)
	if trap && len(buffers.Work) < split+nj+np {
		return &InvalidInputError{"work", "wrong length"}
	}
	work, spare := buffers.Work[:split], buffers.Work[split:]
	for i, tank := range model.Tanks {
		results.Levels[i] = tank.InitLevel
	}
	counter := T(0)
	for s := 0; s < model.Steps; s++ {
		level, next := results.Levels[s*nt:(s+1)*nt], results.Levels[(s+1)*nt:(s+2)*nt]
		heads, flows := results.Heads[s*nj:(s+1)*nj], results.Flows[s*np:(s+1)*np]
		if err := epsSolveAt(model, options, buffers, level, work, heads, flows, counter); err != nil {
			return err
		}
		var endFlows []T
		if trap {
			endFlows = spare[nj : nj+np]
			// next holds the predicted levels until the final step overwrites it.
			if err := advanceEpsTanks(model, curves, level, next, flows, nil); err != nil {
				return err
			}
			if err := epsSolveAt(model, options, buffers, next, work, spare[:nj], endFlows, counter); err != nil {
				return err
			}
		}
		if err := advanceEpsTanks(model, curves, level, next, flows, endFlows); err != nil {
			return err
		}
		counter++
	}
	return nil
}
