package fluidnetwork

// Numbers with an uncertainty: the types and the shared core of the uncertain
// functions. The plain functions do not change and do not call this file.
// The output variance is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j].
// Unavailable outputs have NaN in Value and StdDev and a reason in Err.

import (
	"errors"
	"fmt"
	"math"
)

// Measured is one measured number: a value and its standard deviation.
type Measured[T Float] struct {
	Value  T
	StdDev T
}

// NewMeasured makes a measured number. StdDev must be finite and not negative.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(value) {
		return Measured[T]{}, &InvalidInputError{Name: "value", Reason: "must be finite"}
	}
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &InvalidStdDevError{Name: "value"}
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// ExactMeasured makes a number with StdDev 0.
func ExactMeasured[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// Warning accompanies a full result.
type Warning struct {
	// Kind is "near_limit".
	Kind string
	// Input names the input (or the seam) that causes the warning.
	Input string
}

// String shows the warning as kind: input.
func (w Warning) String() string { return w.Kind + ": " + w.Input }

func nearLimit(input string) *Warning { return &Warning{Kind: "near_limit", Input: input} }

// Uncertain is a value with its standard deviation and an optional warning.
// When Err is not nil the output is unavailable and Value and StdDev are NaN.
type Uncertain[T Float] struct {
	Value   T
	StdDev  T
	Warning *Warning
	Err     error
}

// String shows value +/- std_dev and the warning, or the reason.
func (u Uncertain[T]) String() string {
	if u.Err != nil {
		return "unavailable: " + u.Err.Error()
	}
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is the result of a propagate call for one output: it holds the
// full gradient, one partial derivative for each input (also an exact input).
type Propagated[T Float] struct {
	Value    T
	StdDev   T
	Gradient []T
	Warning  *Warning
	Err      error
}

// Available reports whether the output has a standard deviation.
func (p Propagated[T]) Available() bool { return p.Err == nil }

// Uncertain drops the gradient.
func (p Propagated[T]) Uncertain() Uncertain[T] {
	return Uncertain[T]{Value: p.Value, StdDev: p.StdDev, Warning: p.Warning, Err: p.Err}
}

// String shows the result like Uncertain does.
func (p Propagated[T]) String() string { return p.Uncertain().String() }

// InvalidStdDevError says that a StdDev is negative, infinite or NaN.
type InvalidStdDevError struct{ Name string }

func (e *InvalidStdDevError) Error() string {
	return "invalid std_dev of " + e.Name + ": must be finite and not negative"
}

// InvalidCorrelationError says that a correlation matrix is not valid.
type InvalidCorrelationError struct{ Reason string }

func (e *InvalidCorrelationError) Error() string { return "invalid correlation: " + e.Reason }

// NoOutputError says that no output is available.
type NoOutputError struct{ Reason string }

func (e *NoOutputError) Error() string { return "no output available: " + e.Reason }

// UnavailableError is the Err of one unavailable output.
type UnavailableError struct{ Reason, Input string }

func (e *UnavailableError) Error() string { return e.Reason + " (" + e.Input + ")" }

// spec is one input in float64: name, value, standard deviation, lower limit.
type spec struct {
	name string
	x, u float64
	lo   float64
}

var noLimit = math.Inf(-1)

func notFinite(v float64) bool { return math.IsNaN(v) || math.IsInf(v, 0) }

// makeSpecs validates the standard deviations, then the nominal values
// against the lower limits, and gives the inputs in float64.
func makeSpecs[T Float](names []string, x, sd []T, lo []float64) ([]spec, error) {
	n := len(names)
	if len(x) != n || len(sd) != n || len(lo) != n {
		return nil, &InvalidInputError{Name: "length", Reason: "the slices differ in length"}
	}
	out := make([]spec, n)
	for i := range out {
		if !isFinite(sd[i]) || sd[i] < 0 {
			return nil, &InvalidStdDevError{Name: names[i]}
		}
		out[i] = spec{name: names[i], x: float64(x[i]), u: float64(sd[i]), lo: lo[i]}
	}
	for _, s := range out {
		if notFinite(s.x) || s.x < s.lo {
			return nil, &InvalidInputError{Name: s.name, Reason: "out of range"}
		}
	}
	return out, nil
}

// makeCorr checks a correlation matrix (nil means identity) and gives it in float64.
func makeCorr[T Float](corr [][]T, n int) ([][]float64, error) {
	r := make([][]float64, n)
	for i := range r {
		r[i] = make([]float64, n)
	}
	if corr == nil {
		for i := range r {
			r[i][i] = 1
		}
		return r, nil
	}
	bad := func(reason string) ([][]float64, error) {
		return nil, &InvalidCorrelationError{Reason: reason}
	}
	if len(corr) != n {
		return bad("the matrix has the wrong size")
	}
	for i, row := range corr {
		if len(row) != n {
			return bad("the matrix has the wrong size")
		}
		for j, v := range row {
			r[i][j] = float64(v)
			if notFinite(r[i][j]) {
				return bad("an entry is not finite")
			}
		}
	}
	if reason := checkSymmetry(r); reason != "" {
		return bad(reason)
	}
	if !isPSD(r) {
		return bad("the matrix is not positive semidefinite")
	}
	return r, nil
}

func checkSymmetry(r [][]float64) string {
	for i := range r {
		if r[i][i] != 1 {
			return "the diagonal is not 1"
		}
		for j := 0; j < i; j++ {
			if r[i][j] != r[j][i] {
				return "the matrix is not symmetric"
			}
		}
	}
	return ""
}

// isPSD is a Cholesky test with a tolerance: a pivot below -1e-12 fails.
func isPSD(r [][]float64) bool {
	n := len(r)
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := r[j][j]
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -1e-12 {
			return false
		}
		piv := 0.0
		if d > 1e-12 {
			piv = math.Sqrt(d)
		}
		l[j][j] = piv
		for i := j + 1; i < n; i++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			if piv > 0 {
				l[i][j] = s / piv
			} else if math.Abs(s) > 1e-9 {
				return false
			}
		}
	}
	return true
}

// variance is the full correlated gradient sum; exact inputs contribute zero.
func variance(g []float64, s []spec, r [][]float64) float64 {
	v := 0.0
	for i := range g {
		for j := range g {
			if s[i].u > 0 && s[j].u > 0 {
				v += g[i] * g[j] * s[i].u * s[j].u * r[i][j]
			}
		}
	}
	if v > 0 {
		return v
	}
	return 0
}

func unavailable[T Float](reason, input string) Propagated[T] {
	nan := T(math.NaN())
	return Propagated[T]{Value: nan, StdDev: nan, Err: &UnavailableError{Reason: reason, Input: input}}
}

// rangeWarning gives the near_limit warning of the first input whose 2 sigma
// interval leaves its range, and whether any input is uncertain.
func rangeWarning(s []spec) (*Warning, bool) {
	var warning *Warning
	anyU := false
	for _, sp := range s {
		if sp.u > 0 {
			anyU = true
			if warning == nil && sp.x-2*sp.u < sp.lo {
				warning = nearLimit(sp.name)
			}
		}
	}
	return warning, anyU
}

// combine joins the gradients of the sides near the point into one result.
// sides[0] is the side of the nominal point. step is the largest step of this
// output across the near seams. A corner (step at most 0.01 u) gives u+step
// and the gradient of the side with the largest u, scaled by (u+step)/u; a
// jump makes the output unavailable. full also refuses a derivative that is
// not finite for an exact input.
func combine[T Float](value T, s []spec, r [][]float64, sides [][]float64, step float64, seam string, full bool) Propagated[T] {
	for _, g := range sides {
		for i, gi := range g {
			if (full || s[i].u > 0) && notFinite(gi) {
				return unavailable[T]("the slope is not finite here", s[i].name)
			}
		}
	}
	best, u := 0, 0.0
	for k, g := range sides {
		if sd := math.Sqrt(variance(g, s, r)); sd > u {
			u, best = sd, k
		}
	}
	warning, anyU := rangeWarning(s)
	std := u
	grad := make([]float64, len(s))
	if best < len(sides) {
		copy(grad, sides[best])
	}
	if anyU && len(sides) > 1 {
		if step > 0.01*u || math.IsNaN(step) {
			return unavailable[T]("the output jumps within 2 standard deviations", seam)
		}
		std = u + step
		if u > 0 {
			for i := range grad {
				grad[i] *= std / u
			}
		}
		if warning == nil {
			warning = nearLimit(seam)
		}
	}
	gradient := make([]T, len(s))
	for i, g := range grad {
		if !notFinite(g) {
			gradient[i] = T(g)
		}
	}
	return Propagated[T]{Value: value, StdDev: T(std), Gradient: gradient, Warning: warning}
}

// pairOutputs gives an error when neither output is available.
func pairOutputs[T Float](a, b Propagated[T]) ([2]Propagated[T], error) {
	if a.Err != nil && b.Err != nil {
		return [2]Propagated[T]{a, b}, &NoOutputError{Reason: "no output has a correct standard deviation here"}
	}
	return [2]Propagated[T]{a, b}, nil
}

// singleOutput gives an error when the output is not available.
func singleOutput[T Float](a Propagated[T]) (Propagated[T], error) {
	var ue *UnavailableError
	if errors.As(a.Err, &ue) {
		return a, &NoOutputError{Reason: ue.Reason}
	}
	return a, nil
}

// law holds the inputs of a power law h = sign(q) k |q|^e0 x1^e1 ... (input 0 is q).
type law[T Float] struct {
	x, sd []T
	corr  [][]T
	names []string
	lo    []float64
	exps  []float64
	full  bool
}

func (l law[T]) prepare() ([]spec, [][]float64, error) {
	s, err := makeSpecs(l.names, l.x, l.sd, l.lo)
	if err != nil {
		return nil, nil, err
	}
	if len(l.exps) != len(s) {
		return nil, nil, &InvalidInputError{Name: "exps", Reason: "the slices differ in length"}
	}
	r, err := makeCorr(l.corr, len(s))
	return s, r, err
}

// powerPair gives [h, dh/dq] of a power law with their uncertainty.
func powerPair[T Float](plain [2]T, l law[T]) ([2]Propagated[T], error) {
	s, r, err := l.prepare()
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	h, g, q := float64(plain[0]), float64(plain[1]), s[0].x
	gh := make([]float64, len(s))
	gg := make([]float64, len(s))
	for i := 1; i < len(s); i++ {
		gh[i] = h * l.exps[i] / s[i].x
		gg[i] = g * l.exps[i] / s[i].x
	}
	gh[0] = g
	if q == 0 {
		gg[0] = math.NaN()
	} else {
		gg[0] = (l.exps[0] - 1) * g / q
	}
	var outH, outG Propagated[T]
	if s[0].u > 0 && math.Abs(q) <= 2*s[0].u {
		other := append([]float64(nil), gh...)
		for i := 1; i < len(other); i++ {
			other[i] = -other[i]
		}
		outH = combine(plain[0], s, r, [][]float64{gh, other}, 0, l.names[0], l.full)
		outG = unavailable[T]("the slope depends on the direction near q = 0", l.names[0])
	} else {
		outH = combine(plain[0], s, r, [][]float64{gh}, 0, l.names[0], l.full)
		outG = combine(plain[1], s, r, [][]float64{gg}, 0, l.names[0], l.full)
	}
	return pairOutputs(outH, outG)
}

// powerSingle gives one output that is a product of powers of the inputs.
func powerSingle[T Float](plain T, l law[T]) (Propagated[T], error) {
	s, r, err := l.prepare()
	if err != nil {
		return Propagated[T]{}, err
	}
	v := float64(plain)
	g := make([]float64, len(s))
	for i := range g {
		g[i] = v * l.exps[i] / s[i].x
	}
	return singleOutput(combine(plain, s, r, [][]float64{g}, 0, l.names[0], l.full))
}
