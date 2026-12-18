package fluidnetwork

import (
	"slices"
	"strconv"
	"strings"
)

// Layout rules are those of inp.go: ';' starts a comment, fields split at spaces and tabs,
// section names are not case sensitive and [END] ends the file. Unit definitions: 1 inch =
// 25.4 mm and 1 ft = 0.3048 m, both exact.

func inpWords(data string) []string {
	return strings.FieldsFunc(data, func(r rune) bool { return r == ' ' || r == '\t' })
}

// inpRows calls row(line, words) for each data line of the section name.
func inpRows(text, name string, row func(int, []string) error) error {
	inside := false
	for i, raw := range strings.Split(text, "\n") {
		data, _, _ := strings.Cut(strings.TrimSuffix(raw, "\r"), ";")
		data = strings.Trim(data, " \t\r")
		if data == "" {
			continue
		}
		if strings.HasPrefix(data, "[") {
			head, _, ok := strings.Cut(data[1:], "]")
			if !ok {
				return inpParse(i+1, "bad section header")
			}
			if inpEqual(head, "END") {
				break
			}
			inside = inpEqual(head, name)
		} else if inside {
			if err := row(i+1, inpWords(data)); err != nil {
				return err
			}
		}
	}
	return nil
}

// inpWordAt returns words[i] or a ParseError for too few fields.
func inpWordAt(words []string, i, line int) (string, error) {
	if i >= len(words) {
		return "", inpParse(line, "too few fields")
	}
	return words[i], nil
}

// inpNumAt parses words[i] as a finite number rounded to T.
func inpNumAt[T Float](words []string, i, line int) (T, error) {
	w, err := inpWordAt(words, i, line)
	if err != nil {
		return 0, err
	}
	return inpNumber[T](w, line)
}

// InpPatternRead reads the multipliers of the pattern id from [PATTERNS] into out and returns their
// count. A pattern may span several lines; values join in file order. An absent id gives 0.
// Errors: ParseError for a bad number or a line with only an id; InvalidInputError named out when out is too short.
func InpPatternRead[T Float](text, id string, out []T) (int, error) {
	count := 0
	err := inpRows(text, "PATTERNS", func(line int, words []string) error {
		if len(words) == 0 || words[0] != id {
			return nil
		}
		if len(words) == 1 {
			return inpParse(line, "too few fields")
		}
		for i := range words[1:] {
			if count >= len(out) {
				return &InvalidInputError{"out", "too short"}
			}
			v, err := inpNumAt[T](words, i+1, line)
			if err != nil {
				return err
			}
			out[count] = v
			count++
		}
		return nil
	})
	return count, err
}

// InpCurveRead reads the (x, y) points of the curve id from [CURVES] into out and returns their
// count. Units stay those of the file. An absent id gives 0.
// Errors: ParseError for a bad number or too few fields; InvalidInputError named out when out is too short.
func InpCurveRead[T Float](text, id string, out [][2]T) (int, error) {
	count := 0
	err := inpRows(text, "CURVES", func(line int, words []string) error {
		if len(words) == 0 || words[0] != id {
			return nil
		}
		x, err := inpNumAt[T](words, 1, line)
		if err != nil {
			return err
		}
		y, err := inpNumAt[T](words, 2, line)
		if err != nil {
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

// InpPump is one row of [PUMPS]: id node1 node2 [HEAD curve] [POWER p] [SPEED s].
// Speed is 1 when missing; HasCurve and HasPower tell whether Curve and Power were given.
type InpPump[T Float] struct {
	ID, Node1, Node2 string
	Curve            string
	HasCurve         bool
	Power            T
	HasPower         bool
	Speed            T
}

// InpPumpRead reads the pump at zero-based index of [PUMPS]; it returns nil when there are fewer pumps.
// Keywords are not case sensitive. Errors: ParseError for too few fields, a keyword without a value,
// an unknown keyword or a bad number.
func InpPumpRead[T Float](text string, index int) (*InpPump[T], error) {
	seen := 0
	var found *InpPump[T]
	err := inpRows(text, "PUMPS", func(line int, words []string) error {
		seen++
		if seen != index+1 {
			return nil
		}
		if len(words) < 3 {
			return inpParse(line, "too few fields")
		}
		p := InpPump[T]{ID: words[0], Node1: words[1], Node2: words[2], Speed: 1}
		for i := 3; i < len(words); i += 2 {
			value, err := inpWordAt(words, i+1, line)
			if err != nil {
				return err
			}
			switch {
			case inpEqual(words[i], "HEAD"):
				p.Curve, p.HasCurve = value, true
			case inpEqual(words[i], "POWER"):
				p.Power, err = inpNumber[T](value, line)
				p.HasPower = true
			case inpEqual(words[i], "SPEED"):
				p.Speed, err = inpNumber[T](value, line)
			default:
				err = inpParse(line, "unknown keyword")
			}
			if err != nil {
				return err
			}
		}
		found = &p
		return nil
	})
	return found, err
}

// ValveKind is the type of a valve in [VALVES].
type ValveKind int

// Valve types in the same order as the Rust variants.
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
	ID, Node1, Node2 string
	Diameter         T
	Kind             ValveKind
	Setting          T
	MinorLoss        T
}

// InpValveRead reads the valve at zero-based index of [VALVES]; it returns nil when there are fewer
// valves. The type is PRV, PSV, PBV, FCV, TCV or GPV (not case sensitive); a GPV setting is a number.
// Errors: ParseError for too few fields, a bad number or an unknown type.
func InpValveRead[T Float](text string, index int) (*InpValve[T], error) {
	seen := 0
	var found *InpValve[T]
	err := inpRows(text, "VALVES", func(line int, words []string) error {
		seen++
		if seen != index+1 {
			return nil
		}
		if len(words) < 3 {
			return inpParse(line, "too few fields")
		}
		v := InpValve[T]{ID: words[0], Node1: words[1], Node2: words[2]}
		var err error
		if v.Diameter, err = inpNumAt[T](words, 3, line); err != nil {
			return err
		}
		code, err := inpWordAt(words, 4, line)
		if err != nil {
			return err
		}
		k := slices.IndexFunc([]string{"PRV", "PSV", "PBV", "FCV", "TCV", "GPV"}, func(s string) bool { return inpEqual(code, s) })
		if k < 0 {
			return inpParse(line, "unknown valve type")
		}
		v.Kind = ValveKind(k)
		if v.Setting, err = inpNumAt[T](words, 5, line); err != nil {
			return err
		}
		if len(words) > 6 {
			if v.MinorLoss, err = inpNumAt[T](words, 6, line); err != nil {
				return err
			}
		}
		found = &v
		return nil
	})
	return found, err
}

// InpTimes holds the time settings of [TIMES], in seconds.
type InpTimes[T Float] struct{ Duration, HydraulicStep, PatternStep T }

func inpClockSeconds(words []string, line int) (float64, error) {
	first, err := inpWordAt(words, 0, line)
	if err != nil {
		return 0, err
	}
	bad := inpParse(line, "bad number")
	parse := func(s string) (float64, error) {
		v, e := strconv.ParseFloat(s, 64)
		if e != nil || strings.Trim(s, "0123456789+-.eE") != "" {
			return 0, bad
		}
		return v, nil
	}
	total := 0.0
	if strings.Contains(first, ":") {
		scale := 3600.0
		for _, part := range strings.Split(first, ":") {
			v, e := parse(part)
			if e != nil {
				return 0, e
			}
			total += v * scale
			scale /= 60
		}
	} else {
		unit := "HOURS"
		if len(words) > 1 {
			unit = words[1]
		}
		codes := []string{"SEC", "SECONDS", "MIN", "MINUTES", "HOURS", "DAYS"}
		i := slices.IndexFunc(codes, func(s string) bool { return inpEqual(unit, s) })
		if i < 0 {
			return 0, inpParse(line, "unknown time unit")
		}
		v, e := parse(first)
		if e != nil {
			return 0, e
		}
		total = v * []float64{1, 1, 60, 60, 3600, 86400}[i]
	}
	if !isFinite(total) || total < 0 {
		return 0, bad
	}
	return total, nil
}

// InpTimesRead reads Duration, Hydraulic Timestep and Pattern Timestep of [TIMES] in seconds
// (defaults 0, 3600, 3600). A value is H:MM, H:MM:SS, or a number with a unit (SEC, MIN, HOURS,
// DAYS; hours when no unit). Errors: ParseError for a bad number, an unknown unit or a missing value.
func InpTimesRead[T Float](text string) (InpTimes[T], error) {
	out := [3]float64{0, 3600, 3600}
	err := inpRows(text, "TIMES", func(line int, words []string) error {
		slot, rest := 0, 1
		switch {
		case len(words) > 0 && inpEqual(words[0], "DURATION"):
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

func inpIsUS(units FlowUnits) bool { return units >= CFS && units <= AFD }

// InpLengthFactor returns metres per file length unit: ft for CFS, GPM, MGD, IMGD, AFD; m otherwise.
func InpLengthFactor[T Float](units FlowUnits) T {
	if inpIsUS(units) {
		return T(0.3048)
	}
	return 1
}

// InpDiameterFactor returns metres per file pipe diameter unit: inch for the US flow units, mm otherwise.
func InpDiameterFactor[T Float](units FlowUnits) T {
	if inpIsUS(units) {
		return T(0.0254)
	}
	return T(0.001)
}

// InpConvertSI converts a read network to SI in place: lengths and heads to m, pipe diameters to m,
// junction demands to m³/s. Roughness and minor loss stay as written. A second call converts again.
// Errors: NoValueError when a converted value is not finite in T; the tables may be partly converted.
func InpConvertSI[T Float](units FlowUnits, t *InpTables[T]) error {
	length, dia, flow := InpLengthFactor[T](units), InpDiameterFactor[T](units), FlowUnitFactor[T](units)
	var err error
	scale := func(p *T, f T) {
		*p *= f
		if err == nil && !isFinite(*p) {
			err = &NoValueError{"a result is not a finite value of the type"}
		}
	}
	for i := range t.Junctions {
		scale(&t.Junctions[i].Elevation, length)
		scale(&t.Junctions[i].Demand, flow)
	}
	for i := range t.Reservoirs {
		scale(&t.Reservoirs[i].Head, length)
	}
	for i := range t.Tanks {
		k := &t.Tanks[i]
		for _, p := range []*T{&k.Elevation, &k.InitLevel, &k.MinLevel, &k.MaxLevel, &k.Diameter} {
			scale(p, length)
		}
	}
	for i := range t.Pipes {
		scale(&t.Pipes[i].Length, length)
		scale(&t.Pipes[i].Diameter, dia)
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

func inpWritable[T Float](t *InpTables[T]) bool {
	if len(t.JunctionIDs) != len(t.Junctions) || len(t.ReservoirIDs) != len(t.Reservoirs) ||
		len(t.TankIDs) != len(t.Tanks) || len(t.PipeIDs) != len(t.Pipes) {
		return false
	}
	for _, id := range slices.Concat(t.JunctionIDs, t.ReservoirIDs, t.TankIDs, t.PipeIDs) {
		if id == "" || strings.ContainsAny(id, " \t;[\r\n") {
			return false
		}
	}
	return true
}

// InpWrite writes the six core sections as text into out and returns the byte count. Values keep their
// units and use the shortest decimal that reads back to the same value, so InpRead of the output gives
// the same tables and options. Tank curves, patterns, pump and valve rows are not written. Ids must not
// contain spaces, tabs, ';' or '['. Errors: InvalidInputError named tables for unequal slice lengths, a
// pipe node index out of range or an unreadable id; named options for unknown options; named out when out is too short.
func InpWrite[T Float](o InpOptions, t *InpTables[T], out []byte) (int, error) {
	bad := &InvalidInputError{"tables", "incorrect slice"}
	if !inpWritable(t) {
		return 0, bad
	}
	nodes := slices.Concat(t.JunctionIDs, t.ReservoirIDs, t.TankIDs)
	units := []string{"CFS", "GPM", "MGD", "IMGD", "AFD", "LPS", "LPM", "MLD", "CMH", "CMD"}
	formulas := []string{"H-W", "D-W", "C-M"}
	if o.Units < 0 || int(o.Units) >= len(units) || o.Headloss < 0 || int(o.Headloss) >= len(formulas) {
		return 0, &InvalidInputError{"options", "unknown value"}
	}
	var b strings.Builder
	line := func(parts ...string) { b.WriteString(strings.Join(parts, " ") + "\n") }
	line("[JUNCTIONS]")
	for i, j := range t.Junctions {
		line(t.JunctionIDs[i], inpFormat(j.Elevation), inpFormat(j.Demand))
	}
	line("[RESERVOIRS]")
	for i, r := range t.Reservoirs {
		line(t.ReservoirIDs[i], inpFormat(r.Head))
	}
	line("[TANKS]")
	for i, k := range t.Tanks {
		line(t.TankIDs[i], inpFormat(k.Elevation), inpFormat(k.InitLevel), inpFormat(k.MinLevel), inpFormat(k.MaxLevel), inpFormat(k.Diameter))
	}
	line("[PIPES]")
	for i, p := range t.Pipes {
		if p.Start < 0 || p.Start >= len(nodes) || p.End < 0 || p.End >= len(nodes) {
			return 0, bad
		}
		status := "CLOSED"
		if p.Open {
			status = "OPEN"
		}
		line(t.PipeIDs[i], nodes[p.Start], nodes[p.End], inpFormat(p.Length), inpFormat(p.Diameter), inpFormat(p.Roughness), inpFormat(p.MinorLoss), status)
	}
	line("[OPTIONS]")
	line("UNITS", units[o.Units])
	line("HEADLOSS", formulas[o.Headloss])
	line("[END]")
	if b.Len() > len(out) {
		return 0, &InvalidInputError{"out", "too short"}
	}
	return copy(out, b.String()), nil
}
