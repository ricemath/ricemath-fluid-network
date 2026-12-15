package fluidnetwork

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/fluid-network/internal/fixture"
)

// row is one data row of a fixture file; o, scale and k are NaN on error rows.
type row struct {
	function, errText, mono, group string
	args                           []float64
	o, scale, k, x                 float64
	hasX                           bool
}

type (
	tankData[T Float] struct{ elevation, initLevel, minLevel, maxLevel, diameter T }
	pipeData[T Float] struct {
		start, end                             int
		length, diameter, roughness, minorLoss T
		open                                   bool
	}
	junctionData[T Float] struct{ elevation, demand T }
	netData[T Float]      struct {
		kind, index int
		junctions   []junctionData[T]
		fixed       []T
		pipes       []pipeData[T]
	}
	epsData[T Float] struct {
		kind, index, steps         int
		hydraulicStep, patternStep T
		junctions                  []junctionData[T]
		reservoirs, pattern        []T
		tanks                      []tankData[T]
		pipes                      []pipeData[T]
	}
)

// report is what a replay did: the counts, and the worst route O error in units of
// eps*scale+tiny of its row (the bound is k).
type report struct {
	rows, errorRows, xRows int
	worst                  float64
}

func fixturePath(name string) string { return filepath.Join("testdata", "fixtures", name) }

// fileOf is the name of the fixture file of the type T.
func fileOf[T Float]() string {
	if is32[T]() {
		return "values_f32.tsv"
	}
	return "values.tsv"
}

func num(field string) float64 {
	v, err := strconv.ParseFloat(field, 64)
	if err != nil {
		panic(fmt.Sprintf("bad number %q: %v", field, err))
	}
	return v
}

// rows reads every data row of the fixture file of the type T (the # lines are the header).
func rows[T Float]() []row {
	name := fileOf[T]()
	table, err := fixture.Read(fixturePath(name))
	if err != nil {
		panic(err)
	}
	if strings.Join(table.Columns, "\t") != "function\targs\terror\to\tscale\tk\tx\tmono\tgroup" {
		panic(name + ": column line")
	}
	out := make([]row, 0, len(table.Rows))
	for _, f := range table.Rows {
		r := row{function: f[0], mono: f[7], group: f[8], o: math.NaN(), scale: math.NaN(), k: math.NaN()}
		if f[1] != "-" {
			for _, s := range strings.Split(f[1], ",") {
				r.args = append(r.args, num(s))
			}
		}
		if f[2] != "-" {
			r.errText = f[2]
		} else {
			r.o, r.scale, r.k = num(f[3]), num(f[4]), num(f[5])
		}
		if f[6] != "-" {
			r.x, r.hasX = num(f[6]), true
		}
		out = append(out, r)
	}
	return out
}

// intOf is a count, an index or a code of the fixture arguments (a small non-negative integer).
func intOf[T Float](v T) int {
	f := float64(v)
	if f < 0 || f != math.Trunc(f) || f > 1e9 {
		panic(fmt.Sprintf("not a count: %v", f))
	}
	return int(f)
}

// at is the entry index of a vector result.
func at[T Float](v [2]T, index T) T { return v[intOf(index)] }

// tank is a tank from five values: elevation, init level, min level, max level, diameter.
func tank[T Float](v []T) tankData[T] { return tankData[T]{v[0], v[1], v[2], v[3], v[4]} }

// lossPipe is the pipe of a pipe_loss row from four values: length, diameter, roughness,
// minor loss (start 0, end 1, open).
func lossPipe[T Float](v []T) pipeData[T] { return pipeData[T]{0, 1, v[0], v[1], v[2], v[3], true} }

func pipe7[T Float](p []T) pipeData[T] {
	return pipeData[T]{intOf(p[0]), intOf(p[1]), p[2], p[3], p[4], p[5], intOf(p[6]) != 0}
}

func junction[T Float](p []T) junctionData[T] { return junctionData[T]{p[0], p[1]} }

func chunks[T Float, U any](a []T, width int, f func([]T) U) []U {
	var out []U
	for i := 0; i+width <= len(a); i += width {
		out = append(out, f(a[i:i+width]))
	}
	return out
}

// groups splits a into len(counts) groups of count*width values after the head skip.
func groups[T Float](a []T, skip int, counts, widths []int) [][]T {
	pos, out := skip, make([][]T, 0, len(counts))
	for i, c := range counts {
		out = append(out, a[pos:pos+c*widths[i]])
		pos += c * widths[i]
	}
	return out
}

func ints[T Float](v ...T) []int {
	out := make([]int, len(v))
	for i, x := range v {
		out[i] = intOf(x)
	}
	return out
}

// network decodes a gga_solve row: kind, entry, nj, nf, np, junctions (elevation, demand),
// fixed (head), pipes (start, end, length, diameter, roughness, minor, open).
func network[T Float](a []T) netData[T] {
	g := groups(a, 5, ints(a[2], a[3], a[4]), []int{2, 1, 7})
	return netData[T]{intOf(a[0]), intOf(a[1]), chunks(g[0], 2, junction), g[1], chunks(g[2], 7, pipe7)}
}

// eps decodes an eps_run row: kind, entry, nj, nr, nt, np, steps, hydraulic step, pattern step,
// npat, junctions (elevation, demand), reservoirs (head), tanks (5 values), pipes (7 values as
// in network), pattern (npat values).
func eps[T Float](a []T) epsData[T] {
	g := groups(a, 10, ints(a[2], a[3], a[4], a[5], a[9]), []int{2, 1, 5, 7, 1})
	return epsData[T]{
		kind: intOf(a[0]), index: intOf(a[1]), steps: intOf(a[6]), hydraulicStep: a[7], patternStep: a[8],
		junctions: chunks(g[0], 2, junction), reservoirs: g[1], tanks: chunks(g[2], 5, tank),
		pipes: chunks(g[3], 7, pipe7), pattern: g[4],
	}
}

var inpFiles = [...]string{
	"net_1.inp", "net_2.inp", "bad_node.inp", "bad_number.inp",
	"bad_status.inp", "before_section.inp", "few_fields.inp", "bad_units.inp",
}

// inpText is the text of the input file with the number file (1 to 8) of an inp_* row.
func inpText[T Float](file T) string {
	data, err := os.ReadFile(filepath.Clean(fixturePath(inpFiles[intOf(file)-1])))
	if err != nil {
		panic(err)
	}
	return string(data)
}

func errorMatches(want string, err error) bool {
	var in *InvalidInputError
	var pe *ParseError
	switch {
	case strings.HasPrefix(want, "InvalidInput:"):
		return errors.As(err, &in) && in.Name == strings.TrimPrefix(want, "InvalidInput:")
	case strings.HasPrefix(want, "Parse:"):
		return errors.As(err, &pe) && strconv.Itoa(pe.Line) == strings.TrimPrefix(want, "Parse:")
	case want == "Singular":
		return errors.Is(err, ErrSingular)
	}
	return errors.Is(err, ErrNoValue)
}

// tally holds the state of one replay: the report, the failures and the last value per group.
type tally struct {
	report
	failures  []string
	last      map[string][2]float64
	eps, tiny float64
}

// check applies the rules of replay to one row; got and err are the result of the function.
func (s *tally) check(r *row, at string, got float64, err error) {
	s.rows++
	if r.errText != "" {
		s.errorRows++
		if !errorMatches(r.errText, err) {
			s.failures = append(s.failures, fmt.Sprintf("%s: expected %s, got %v (%v)", at, r.errText, got, err))
		}
		return
	}
	if err != nil {
		s.failures = append(s.failures, fmt.Sprintf("%s: expected %e, got the error %v", at, r.o, err))
		return
	}
	unit := s.eps*r.scale + s.tiny
	bound := r.k * unit
	s.worst = max(s.worst, math.Abs(got-r.o)/unit)
	if !(math.Abs(got-r.o) <= bound) {
		s.failures = append(s.failures, fmt.Sprintf("%s: route O: got %e, oracle %e, error %e, bound %e",
			at, got, r.o, math.Abs(got-r.o), bound))
	}
	if r.hasX {
		s.xRows++
		if !(math.Abs(got-r.x) <= bound+math.Abs(r.x-r.o)) {
			s.failures = append(s.failures, fmt.Sprintf("%s: route X: got %e, float64 %e", at, got, r.x))
		}
	}
	if r.mono != "-" {
		if prev, ok := s.last[r.group]; ok {
			step := prev[0] - got
			if r.mono == "up" {
				step = got - prev[0]
			}
			if !(-step <= 2*max(bound, prev[1])) {
				s.failures = append(s.failures, fmt.Sprintf("%s: route P: not %s: %e then %e", at, r.mono, prev[0], got))
			}
		}
		s.last[r.group] = [2]float64{got, bound}
	}
}

// replayRows replays every row of function through f(args), in the type T, and returns the
// report and the failure lines. The rules: an error row must give its error kind (and input
// name or line); route O: |y-o| <= k*(eps*scale+tiny) with tiny the smallest normal value of T;
// route X: |y-x| <= bound+|x-o| where the row has an x; route P: over the rows of one group in
// file order, no step against the direction larger than 2*max(bound of the two rows).
func replayRows[T Float](function string, f func([]T) (T, error)) (summary report, failures []string) {
	file := fileOf[T]()
	tiny := math.Ldexp(1, -1022)
	if is32[T]() {
		tiny = math.Ldexp(1, -126)
	}
	s := &tally{eps: float64(epsilon[T]()), tiny: tiny, last: map[string][2]float64{}}
	records := rows[T]()
	for index := range records {
		r := &records[index]
		if r.function != function {
			continue
		}
		a := make([]T, len(r.args))
		for i, v := range r.args {
			a[i] = fromF64[T](v)
		}
		got, err := f(a)
		s.check(r, fmt.Sprintf("%s %s%v", file, function, r.args), float64(got), err)
	}
	return s.report, s.failures
}

// failedRows is the text of one t.Errorf of a replay with failures.
func failedRows(file, function string, failures []string) string {
	return fmt.Sprintf("failed rows: %s %s: %d\n%s", file, function, len(failures), strings.Join(failures, "\n"))
}

// replay runs replayRows; it fails when the function has no row, and reports all failures in one
// t.Errorf that starts with "failed rows".
func replay[T Float](t *testing.T, function string, f func([]T) (T, error)) report {
	t.Helper()
	r, failures := replayRows(function, f)
	if r.rows == 0 {
		t.Fatalf("%s: no rows of %s", fileOf[T](), function)
	}
	if len(failures) > 0 {
		t.Errorf("%s", failedRows(fileOf[T](), function, failures))
	}
	t.Logf("%s %s: rows %d, error rows %d, x rows %d, worst %.3g of the bound", fileOf[T](), function,
		r.rows, r.errorRows, r.xRows, r.worst)
	return r
}

// replayEntry replays a function with a vector result: the first argument is the entry (at).
func replayEntry[T Float](t *testing.T, function string, f func([]T) ([2]T, error)) report {
	t.Helper()
	return replay(t, function, func(a []T) (T, error) {
		v, err := f(a)
		return at(v, a[0]), err
	})
}

func TestReplayDecodersAndFloatHelpers(t *testing.T) {
	probe := []float64{1, 0, 1, 1, 1, 5, 0.25, 40, 1, 0, 100, 0.2, 120, 0, 1}
	n := network(probe)
	if n.kind != 1 || n.index != 0 || n.pipes[0].start != 1 || len(n.junctions) != 1 || len(n.fixed) != 1 {
		t.Fatalf("network decoder: %+v", n)
	}
	e := eps([]float32{2, 1, 1, 0, 1, 1, 2, 60, 120, 2, 5, 0.1, 30, 1, 0, 4, 2, 1, 0, 50, 0.3, 130, 0, 0, 1, 0.5})
	if e.steps != 2 || len(e.tanks) != 1 || len(e.pattern) != 2 || e.pipes[0].open || e.hydraulicStep != 60 || e.patternStep != 120 {
		t.Fatalf("eps decoder: %+v", e)
	}
	if p := lossPipe([]float64{1, 2, 3, 4}); p.minorLoss != 4 || !p.open || tank([]float64{1, 2, 3, 4, 5}).diameter != 5 {
		t.Fatal("pipe or tank decoder")
	}
	if !strings.Contains(inpText(1.0), "[PIPES]") || at([2]float64{0, 1}, 1) != 1 || fileOf[float32]() != "values_f32.tsv" {
		t.Fatal("input text, entry or file name")
	}
}

func TestReplayFloatHelpers(t *testing.T) {
	if !is32[float32]() || is32[float64]() || epsilon[float32]() != 1.1920929e-07 || epsilon[float64]() != 2.220446049250313e-16 {
		t.Fatal("type constants")
	}
	if abs(-2.5) != 2.5 || sqrt(float32(2.25)) != 1.5 || powf(2.0, 10) != 1024 || ln(1.0) != 0 || ln1p(0.0) != 0 ||
		log10(1000.0) != 3 || exp(0.0) != 1 || floor(-1.5) != -2 || isFinite(math.NaN()) || isFinite(float32(math.Inf(1))) {
		t.Fatal("float wrappers")
	}
}

func TestReplayChecks(t *testing.T) {
	if checkPositive("l", 0.0) == nil || checkNonNegative("k", -1.0) == nil || checkFinite("q", math.Inf(-1)) == nil ||
		checkPositive("l", 2.0) != nil || checkNonNegative("k", 0.0) != nil || checkFinite("q", -3.0) != nil {
		t.Fatal("checks")
	}
	if _, err := values([2]float64{1, math.Inf(1)}); !errors.Is(err, ErrNoValue) {
		t.Fatal("values")
	}
}

func TestReplayRejectsAWrongResult(t *testing.T) {
	wrong := func(a []float64) (float64, error) {
		v, err := EmitterFlow(a[1], a[2], a[3])
		return at(v, a[0]) * (1 + 1e-6), err
	}
	r, failures := replayRows("emitter_flow", wrong)
	if r.rows != 111 || len(failures) == 0 || !strings.HasPrefix(failedRows("values.tsv", "emitter_flow", failures), "failed rows") {
		t.Fatalf("the replay accepted a wrong function: %d rows, %d failures", r.rows, len(failures))
	}
	if r, _ := replayRows("no_such_function", wrong); r.rows != 0 {
		t.Fatal("rows of a missing function")
	}
}
