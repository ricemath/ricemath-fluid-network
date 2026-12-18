package fluidnetwork

import (
	"slices"
	"strconv"
	"strings"
)

// Layout rules are those of inp.go. Unit definitions: 1 inch = 25.4 mm and 1 ft = 0.3048 m, exact.

// inpRows calls row(line, words) for each data line of the section name.
func inpRows(text, name string, row func(int, []string) error) error {
	inside := false
	for i, raw := range strings.Split(text, "\n") {
		data, _, _ := strings.Cut(raw, ";")
		data = strings.TrimSpace(data)
		if data == "" {
			continue
		}
		if data[0] == '[' {
			head, _, ok := strings.Cut(data[1:], "]")
			if !ok {
				return inpParse(i+1, "bad section header")
			}
			if inpEqual(head, "END") {
				break
			}
			inside = inpEqual(head, name)
		} else if inside {
			if err := row(i+1, strings.Fields(data)); err != nil {
				return err
			}
		}
	}
	return nil
}

// inpNumAt parses words[i] as a finite number; ParseError when missing or bad.
func inpNumAt[T Float](words []string, i, line int) (T, error) {
	if i >= len(words) {
		return 0, inpParse(line, "too few fields")
	}
	return inpNumber[T](words[i], line)
}

func cmpOr(a, b error) error {
	if a != nil {
		return a
	}
	return b
}

// inpNth runs parse on the row at zero-based index of section name.
func inpNth(text, name string, index int, parse func(int, []string) error) error {
	seen := 0
	return inpRows(text, name, func(line int, words []string) error {
		seen++
		if seen != index+1 {
			return nil
		}
		return parse(line, words)
	})
}

// InpPatternRead reads the multipliers of pattern id from [PATTERNS] into out; returns their count (0 when absent).
// Lines of one pattern join in file order. Errors: ParseError; InvalidInputError named out when too short.
func InpPatternRead[T Float](text, id string, out []T) (int, error) {
	count := 0
	err := inpRows(text, "PATTERNS", func(line int, words []string) error {
		if words[0] != id {
			return nil
		}
		if len(words) == 1 {
			return inpParse(line, "too few fields")
		}
		for i := 1; i < len(words); i++ {
			v, err := inpNumAt[T](words, i, line)
			if err != nil {
				return err
			}
			if count >= len(out) {
				return &InvalidInputError{"out", "too short"}
			}
			out[count] = v
			count++
		}
		return nil
	})
	return count, err
}

// InpCurveRead reads the (x, y) points of curve id from [CURVES] into out; returns their count (0 when absent).
// Errors: ParseError; InvalidInputError named out when too short.
func InpCurveRead[T Float](text, id string, out [][2]T) (int, error) {
	count := 0
	err := inpRows(text, "CURVES", func(line int, words []string) error {
		if words[0] != id {
			return nil
		}
		x, err := inpNumAt[T](words, 1, line)
		y, err2 := inpNumAt[T](words, 2, line)
		if err = cmpOr(err, err2); err != nil {
			return err
		}
		if count >= len(out) {
			return &InvalidInputError{"out", "too short"}
		}
		out[count] = [2]T{x, y}
		count++
		return nil
	})
	return count, err
}

// InpPump is one row of [PUMPS]: id node1 node2 [HEAD curve] [POWER p] [SPEED s]. Speed is 1 when missing.
type InpPump[T Float] struct {
	ID, Node1, Node2, Curve string
	HasCurve, HasPower      bool
	Power, Speed            T
}

// InpPumpRead reads the pump at zero-based index; nil when there are fewer. Keywords ignore case.
// Errors: ParseError for too few fields, an unknown keyword or a bad number.
func InpPumpRead[T Float](text string, index int) (*InpPump[T], error) {
	var found *InpPump[T]
	err := inpNth(text, "PUMPS", index, func(line int, words []string) error {
		if len(words) < 3 {
			return inpParse(line, "too few fields")
		}
		p := InpPump[T]{ID: words[0], Node1: words[1], Node2: words[2], Speed: 1}
		var err error
		for i := 3; i < len(words) && err == nil; i += 2 {
			switch {
			case i+1 >= len(words):
				err = inpParse(line, "too few fields")
			case inpEqual(words[i], "HEAD"):
				p.Curve, p.HasCurve = words[i+1], true
			case inpEqual(words[i], "POWER"):
				p.Power, err = inpNumAt[T](words, i+1, line)
				p.HasPower = true
			case inpEqual(words[i], "SPEED"):
				p.Speed, err = inpNumAt[T](words, i+1, line)
			default:
				err = inpParse(line, "unknown keyword")
			}
		}
		found = &p
		return err
	})
	return found, err
}

// ValveKind is the type of a valve in [VALVES], in the order of the Rust variants.
type ValveKind int

// Valve types.
const (
	ValvePRV ValveKind = iota
	ValvePSV
	ValvePBV
	ValveFCV
	ValveTCV
	ValveGPV
)

// InpValve is one row of [VALVES]: id node1 node2 diameter type setting [minor_loss].
type InpValve[T Float] struct {
	ID, Node1, Node2             string
	Kind                         ValveKind
	Diameter, Setting, MinorLoss T
}

// InpValveRead reads the valve at zero-based index; nil when there are fewer.
// Errors: ParseError for too few fields, a bad number or an unknown type.
func InpValveRead[T Float](text string, index int) (*InpValve[T], error) {
	var found *InpValve[T]
	err := inpNth(text, "VALVES", index, func(line int, words []string) error {
		if len(words) < 6 {
			return inpParse(line, "too few fields")
		}
		v := InpValve[T]{ID: words[0], Node1: words[1], Node2: words[2]}
		k := slices.IndexFunc([]string{"PRV", "PSV", "PBV", "FCV", "TCV", "GPV"}, func(s string) bool { return inpEqual(words[4], s) })
		if k < 0 {
			return inpParse(line, "unknown valve type")
		}
		v.Kind = ValveKind(k)
		var err error
		for _, f := range []struct {
			at int
			to *T
		}{{3, &v.Diameter}, {5, &v.Setting}, {6, &v.MinorLoss}} {
			if f.at < len(words) {
				if *f.to, err = inpNumAt[T](words, f.at, line); err != nil {
					return err
				}
			}
		}
		found = &v
		return nil
	})
	return found, err
}

// InpTimes holds the time settings of [TIMES], in seconds.
type InpTimes[T Float] struct{ Duration, HydraulicStep, PatternStep T }

// inpClockSeconds reads H:MM[:SS] or a number with an optional unit (hours when none).
func inpClockSeconds(words []string, line int) (float64, error) {
	if len(words) == 0 {
		return 0, inpParse(line, "too few fields")
	}
	total, scale := 0.0, 3600.0
	parts := strings.Split(words[0], ":")
	if len(parts) == 1 && len(words) > 1 {
		i := slices.IndexFunc([]string{"SEC", "SECONDS", "MIN", "MINUTES", "HOURS", "DAYS"}, func(s string) bool { return inpEqual(words[1], s) })
		if i < 0 {
			return 0, inpParse(line, "unknown time unit")
		}
		scale = []float64{1, 1, 60, 60, 3600, 86400}[i]
	}
	for _, part := range parts {
		v, err := inpNumber[float64](part, line)
		if err != nil || v < 0 {
			return 0, inpParse(line, "bad number")
		}
		total += v * scale
		scale /= 60
	}
	return total, nil
}

// InpTimesRead reads Duration, Hydraulic Timestep and Pattern Timestep of [TIMES] in seconds
// (defaults 0, 3600, 3600). Errors: ParseError for a bad number, an unknown unit or a missing value.
func InpTimesRead[T Float](text string) (InpTimes[T], error) {
	out := [3]float64{0, 3600, 3600}
	err := inpRows(text, "TIMES", func(line int, words []string) error {
		slot, rest := 0, 1
		switch {
		case inpEqual(words[0], "DURATION"):
		case len(words) > 1 && inpEqual(words[1], "TIMESTEP") && inpEqual(words[0], "HYDRAULIC"):
			slot, rest = 1, 2
		case len(words) > 1 && inpEqual(words[1], "TIMESTEP") && inpEqual(words[0], "PATTERN"):
			slot, rest = 2, 2
		default:
			return nil
		}
		v, err := inpClockSeconds(words[rest:], line)
		if err == nil {
			out[slot] = v
		}
		return err
	})
	return InpTimes[T]{T(out[0]), T(out[1]), T(out[2])}, err
}

func inpUS(u FlowUnits) bool { return u >= CFS && u <= AFD }

// InpLengthFactor returns metres per file length unit: ft for the US flow units, m otherwise.
func InpLengthFactor[T Float](units FlowUnits) T {
	if inpUS(units) {
		return T(0.3048)
	}
	return 1
}

// InpDiameterFactor returns metres per file pipe diameter unit: inch for the US flow units, mm otherwise.
func InpDiameterFactor[T Float](units FlowUnits) T {
	if inpUS(units) {
		return T(0.0254)
	}
	return T(0.001)
}

// InpConvertSI converts a read network to SI in place: lengths and heads to m, pipe diameters to m,
// demands to m³/s. Roughness and minor loss stay. Errors: NoValueError when a converted value is not
// finite in T; the tables may be partly converted.
func InpConvertSI[T Float](units FlowUnits, t *InpTables[T]) error {
	length, dia, flow := InpLengthFactor[T](units), InpDiameterFactor[T](units), FlowUnitFactor[T](units)
	var err error
	scale := func(f T, ps ...*T) {
		for _, p := range ps {
			*p *= f
			if err == nil && !isFinite(*p) {
				err = &NoValueError{"a result is not a finite value of the type"}
			}
		}
	}
	for i := range t.Junctions {
		scale(length, &t.Junctions[i].Elevation)
		scale(flow, &t.Junctions[i].Demand)
	}
	for i := range t.Reservoirs {
		scale(length, &t.Reservoirs[i].Head)
	}
	for i := range t.Tanks {
		k := &t.Tanks[i]
		scale(length, &k.Elevation, &k.InitLevel, &k.MinLevel, &k.MaxLevel, &k.Diameter)
	}
	for i := range t.Pipes {
		scale(length, &t.Pipes[i].Length)
		scale(dia, &t.Pipes[i].Diameter)
	}
	return err
}

func inpFormat[T Float](v T) string {
	s := strconv.FormatFloat(float64(v), 'g', -1, 64)
	if !strings.ContainsAny(s, ".eIN") {
		s += ".0"
	}
	return s
}

// InpWrite writes the six core sections into out and returns the byte count. Values use the shortest
// decimal that reads back to the same value, so InpRead of the output gives the same tables and options.
// Patterns, curves, pump and valve rows are not written. Errors: InvalidInputError named tables for
// unequal slice lengths, a pipe node index out of range or an id with space, tab, ';' or '[';
// named options for unknown options; named out when out is too short.
func InpWrite[T Float](o InpOptions, t *InpTables[T], out []byte) (int, error) {
	bad := &InvalidInputError{"tables", "incorrect slice"}
	if len(t.JunctionIDs) != len(t.Junctions) || len(t.ReservoirIDs) != len(t.Reservoirs) ||
		len(t.TankIDs) != len(t.Tanks) || len(t.PipeIDs) != len(t.Pipes) {
		return 0, bad
	}
	nodes := slices.Concat(t.JunctionIDs, t.ReservoirIDs, t.TankIDs)
	for _, id := range slices.Concat(nodes, t.PipeIDs) {
		if id == "" || strings.ContainsAny(id, " \t;[\r\n") {
			return 0, bad
		}
	}
	units := []string{"CFS", "GPM", "MGD", "IMGD", "AFD", "LPS", "LPM", "MLD", "CMH", "CMD"}
	formulas := []string{"H-W", "D-W", "C-M"}
	if o.Units < 0 || int(o.Units) >= len(units) || o.Headloss < 0 || int(o.Headloss) >= len(formulas) {
		return 0, &InvalidInputError{"options", "unknown value"}
	}
	var b strings.Builder
	sec := func(name string, n int, row func(int) []string) {
		b.WriteString("[" + name + "]\n")
		for i := 0; i < n; i++ {
			b.WriteString(strings.Join(row(i), " ") + "\n")
		}
	}
	f := inpFormat[T]
	sec("JUNCTIONS", len(t.Junctions), func(i int) []string {
		return []string{t.JunctionIDs[i], f(t.Junctions[i].Elevation), f(t.Junctions[i].Demand)}
	})
	sec("RESERVOIRS", len(t.Reservoirs), func(i int) []string { return []string{t.ReservoirIDs[i], f(t.Reservoirs[i].Head)} })
	sec("TANKS", len(t.Tanks), func(i int) []string {
		k := t.Tanks[i]
		return []string{t.TankIDs[i], f(k.Elevation), f(k.InitLevel), f(k.MinLevel), f(k.MaxLevel), f(k.Diameter)}
	})
	for _, p := range t.Pipes {
		if p.Start < 0 || p.Start >= len(nodes) || p.End < 0 || p.End >= len(nodes) {
			return 0, bad
		}
	}
	sec("PIPES", len(t.Pipes), func(i int) []string {
		p, status := t.Pipes[i], "CLOSED"
		if p.Open {
			status = "OPEN"
		}
		return []string{t.PipeIDs[i], nodes[p.Start], nodes[p.End], f(p.Length), f(p.Diameter), f(p.Roughness), f(p.MinorLoss), status}
	})
	b.WriteString("[OPTIONS]\nUNITS " + units[o.Units] + "\nHEADLOSS " + formulas[o.Headloss] + "\n[END]\n")
	if b.Len() > len(out) {
		return 0, &InvalidInputError{"out", "too short"}
	}
	return copy(out, b.String()), nil
}
