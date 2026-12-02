package fluidnetwork

import (
	"errors"
	"math"
	"strconv"
	"strings"
)

// FlowUnits identifies file flow units. FlowUnitFactor converts them to m³/s.
type FlowUnits int

// Flow units in the same order as the Rust variants.
const (
	CFS FlowUnits = iota
	GPM
	MGD
	IMGD
	AFD
	LPS
	LPM
	MLD
	CMH
	CMD
)

// HeadlossFormula identifies a file formula; values retain file units.
type HeadlossFormula int

// Head loss formula codes used by the input reader.
const (
	HeadlossHazenWilliams HeadlossFormula = iota
	HeadlossDarcyWeisbach
	HeadlossChezyManning
)

// Counts holds dimensionless core section record counts, without validation errors.
// Go uses a distinct type name because InpCounts names the counting function.
type Counts struct{ Junctions, Reservoirs, Tanks, Pipes int }

// InpOptions holds file units and formula, defaulting to GPM and Hazen-Williams.
// It stores selections without converting values or reporting errors.
type InpOptions struct {
	Units    FlowUnits
	Headloss HeadlossFormula
}

// InpTables holds caller storage of exactly the lengths returned by InpCounts.
// IDs refer to input text; values retain file units. InpRead validates lengths.
type InpTables[T Float] struct {
	JunctionIDs  []string
	Junctions    []Junction[T]
	ReservoirIDs []string
	Reservoirs   []FixedHead[T]
	TankIDs      []string
	Tanks        []Tank[T]
	PipeIDs      []string
	Pipes        []Pipe[T]
}

func inpEqual(a, b string) bool              { return len(a) == len(b) && strings.EqualFold(a, b) }
func inpParse(line int, reason string) error { return &ParseError{line, reason} }

func inpVisit(text string, row func(int, int, string) error) error {
	section := -1
	lines := strings.Split(text, "\n")
	for i, raw := range lines {
		if i < len(lines)-1 {
			raw = strings.TrimSuffix(raw, "\r")
		}
		data, _, _ := strings.Cut(raw, ";")
		data = strings.Trim(data, " \t")
		if data == "" {
			continue
		}
		if strings.HasPrefix(data, "[") {
			name, _, ok := strings.Cut(data[1:], "]")
			if !ok {
				return inpParse(i+1, "bad section header")
			}
			if inpEqual(name, "END") {
				break
			}
			section = 5
			for j, s := range []string{"JUNCTIONS", "RESERVOIRS", "TANKS", "PIPES", "OPTIONS"} {
				if inpEqual(name, s) {
					section = j
					break
				}
			}
		} else {
			if section < 0 {
				return inpParse(i+1, "data before section")
			}
			if err := row(i+1, section, data); err != nil {
				return err
			}
		}
	}
	return nil
}

// InpCounts counts data records in four core sections; no units are converted.
// It returns ParseError for bad section headers or data before a section.
// Numbers, node references and options are checked only by InpRead.
func InpCounts(text string) (Counts, error) {
	c := [4]int{}
	err := inpVisit(text, func(_ int, s int, _ string) error {
		if s < 4 {
			c[s]++
		}
		return nil
	})
	return Counts{c[0], c[1], c[2], c[3]}, err
}

func inpFields(data string, line, minimum int) ([8]string, error) {
	var out [8]string
	words := strings.FieldsFunc(data, func(r rune) bool { return r == 32 || r == 9 })
	if len(words) < minimum {
		return out, inpParse(line, "too few fields")
	}
	copy(out[:], words)
	return out, nil
}

func inpNumber[T Float](word string, line int) (T, error) {
	for _, c := range word {
		if !strings.ContainsRune("0123456789+-.eE", c) {
			return 0, inpParse(line, "bad number")
		}
	}
	v, err := strconv.ParseFloat(word, 64)
	// Rust accepts underflow to finite zero; Go also reports a range error.
	if (err != nil && !(v == 0 && errors.Is(err, strconv.ErrRange))) || !isFinite(v) || !isFinite(T(v)) {
		return 0, inpParse(line, "bad number")
	}
	return T(v), nil
}

func inpOption(data string, line int, o *InpOptions) error {
	f, err := inpFields(data, line, 1)
	if err != nil {
		return err
	}
	var codes []string
	switch {
	case inpEqual(f[0], "UNITS"):
		codes = []string{"CFS", "GPM", "MGD", "IMGD", "AFD", "LPS", "LPM", "MLD", "CMH", "CMD"}
	case inpEqual(f[0], "HEADLOSS"):
		codes = []string{"H-W", "D-W", "C-M"}
	default:
		return nil
	}
	for i, c := range codes {
		if inpEqual(f[1], c) {
			if inpEqual(f[0], "UNITS") {
				o.Units = FlowUnits(i)
			} else {
				o.Headloss = HeadlossFormula(i)
			}
			return nil
		}
	}
	return inpParse(line, "unknown option value")
}

func inpNode[T Float](t *InpTables[T], id string, line int) (int, error) {
	offset := 0
	for _, ids := range [][]string{t.JunctionIDs, t.ReservoirIDs, t.TankIDs} {
		for i, name := range ids {
			if name == id {
				return offset + i, nil
			}
		}
		offset += len(ids)
	}
	return 0, inpParse(line, "unknown node")
}

func inpPipe[T Float](data string, line int, t *InpTables[T], i int) error {
	f, err := inpFields(data, line, 6)
	if err != nil {
		return err
	}
	start, err := inpNode(t, f[1], line)
	if err != nil {
		return err
	}
	end, err := inpNode(t, f[2], line)
	if err != nil {
		return err
	}
	var v [4]T
	if f[6] == "" {
		f[6] = "0"
	}
	for j := range v {
		v[j], err = inpNumber[T](f[j+3], line)
		if err != nil {
			return err
		}
	}
	open := f[7] == "" || inpEqual(f[7], "OPEN")
	if !open && !inpEqual(f[7], "CLOSED") {
		return inpParse(line, "bad status")
	}
	t.PipeIDs[i] = f[0]
	t.Pipes[i] = Pipe[T]{start, end, v[0], v[1], v[2], v[3], open}
	return nil
}

func inpRecord[T Float](data string, line, s, i int, t *InpTables[T]) error {
	minimum := 2
	if s == 2 {
		minimum = 6
	}
	f, err := inpFields(data, line, minimum)
	if err != nil {
		return err
	}
	var v [5]T
	count := 1
	switch s {
	case 0:
		count = 2
		if f[2] == "" {
			f[2] = "0"
		}
	case 2:
		count = 5
	}
	for j, word := range f[1 : count+1] {
		v[j], err = inpNumber[T](word, line)
		if err != nil {
			return err
		}
	}
	switch s {
	case 0:
		t.JunctionIDs[i] = f[0]
		t.Junctions[i] = Junction[T]{v[0], v[1]}
	case 1:
		t.ReservoirIDs[i] = f[0]
		t.Reservoirs[i] = FixedHead[T]{v[0]}
	case 2:
		t.TankIDs[i] = f[0]
		t.Tanks[i] = Tank[T]{v[0], v[1], v[2], v[3], v[4]}
	}
	return nil
}

// InpRead parses finite f64 decimal numbers rounded to T; values retain file units.
// Nodes and options precede pipes, so later nodes may be referenced. Errors can
// leave partial writes. IDs share text storage; defaults are GPM and H-W.
// Errors: ParseError from counting first, InvalidInputError named tables for
// incorrect slice lengths, then ParseError in node/option pass before pipe pass.
func InpRead[T Float](text string, t *InpTables[T]) (InpOptions, error) {
	c, err := InpCounts(text)
	if err != nil {
		return InpOptions{}, err
	}
	if t == nil {
		return InpOptions{}, &InvalidInputError{"tables", "incorrect slice length"}
	}
	lengths := [][3]int{{c.Junctions, len(t.Junctions), len(t.JunctionIDs)}, {c.Reservoirs, len(t.Reservoirs), len(t.ReservoirIDs)}, {c.Tanks, len(t.Tanks), len(t.TankIDs)}, {c.Pipes, len(t.Pipes), len(t.PipeIDs)}}
	for _, n := range lengths {
		if n[0] != n[1] || n[0] != n[2] {
			return InpOptions{}, &InvalidInputError{"tables", "incorrect slice length"}
		}
	}
	o := InpOptions{GPM, HeadlossHazenWilliams}
	var indices [4]int
	err = inpVisit(text, func(line, s int, data string) error {
		if s == 4 {
			return inpOption(data, line, &o)
		}
		if s >= 3 {
			return nil
		}
		e := inpRecord(data, line, s, indices[s], t)
		if e == nil {
			indices[s]++
		}
		return e
	})
	if err != nil {
		return InpOptions{}, err
	}
	err = inpVisit(text, func(line, s int, data string) error {
		if s != 3 {
			return nil
		}
		e := inpPipe(data, line, t, indices[3])
		if e == nil {
			indices[3]++
		}
		return e
	})
	if err != nil {
		return InpOptions{}, err
	}
	return o, nil
}

// FlowUnitFactor returns m³/s per file flow unit, using f64 rounded to T.
// Definitions: ft = 0.3048 m, US gal = 0.003785411784 m³, imperial gal =
// 0.00454609 m³, acre-ft = 43560 ft³, day = 86400 s. No errors for valid units;
// unknown Go enum values return NaN. Multiply file flows by the result.
func FlowUnitFactor[T Float](units FlowUnits) T {
	foot := 0.3048
	foot3 := foot * foot * foot
	factors := [...]float64{foot3, 0.003785411784 / 60, 0.003785411784 * 1e6 / 86400, 0.00454609 * 1e6 / 86400, 43560 * foot3 / 86400, 0.001, 0.001 / 60, 1000.0 / 86400, 1.0 / 3600, 1.0 / 86400}
	if units < 0 || int(units) >= len(factors) {
		return T(math.NaN())
	}
	return T(factors[units])
}
