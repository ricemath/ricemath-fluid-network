package fluidnetwork

// Junction has unknown head: pressure head = head - Elevation (m), Demand in
// m^3/s (negative for inflow). Network.Check rejects non-finite fields.
type Junction[T Float] struct{ Elevation, Demand T }

// FixedHead supplies total Head (m). Network.Check rejects non-finite heads.
type FixedHead[T Float] struct{ Head T }

// Pipe connects Start to End (dimensionless node indices); positive flow follows
// that direction. Length and Diameter are in m. Roughness is caller-defined:
// Hazen-Williams C, Darcy-Weisbach m, or Manning s/m^(1/3). MinorLoss is
// dimensionless K. A closed pipe carries zero flow. Network.Check rejects
// invalid indices, nonpositive dimensions/roughness and negative minor loss.
type Pipe[T Float] struct {
	Start, End                             int
	Length, Diameter, Roughness, MinorLoss T
	Open                                   bool
}

// Tank is cylindrical: head = Elevation + level, with all fields in m.
// Check reports invalid finite ranges and level ordering.
type Tank[T Float] struct{ Elevation, InitLevel, MinLevel, MaxLevel, Diameter T }

// Check requires finite tank fields, 0 <= MinLevel <= InitLevel <= MaxLevel,
// and Diameter > 0 (all in m). InvalidInputError names the first invalid field
// in order elevation, min_level, init_level, max_level, diameter.
func (t Tank[T]) Check() error {
	if err := checkFinite("elevation", t.Elevation); err != nil {
		return err
	}
	if err := checkNonNegative("min_level", t.MinLevel); err != nil {
		return err
	}
	if err := checkFinite("init_level", t.InitLevel); err != nil {
		return err
	}
	if t.InitLevel < t.MinLevel {
		return &InvalidInputError{"init_level", "must not be less than min_level"}
	}
	if err := checkFinite("max_level", t.MaxLevel); err != nil {
		return err
	}
	if t.MaxLevel < t.InitLevel {
		return &InvalidInputError{"max_level", "must not be less than init_level"}
	}
	return checkPositive("diameter", t.Diameter)
}

// Network holds SI model slices at one time step. Junctions precede Fixed nodes:
// fixed node f has index len(Junctions) + f. Check validates model inputs.
type Network[T Float] struct {
	Junctions []Junction[T]
	Fixed     []FixedHead[T]
	Pipes     []Pipe[T]
}

// Nodes returns len(Junctions) + len(Fixed), a dimensionless count, without
// validation or errors. Counts must fit in int.
func (n Network[T]) Nodes() int { return len(n.Junctions) + len(n.Fixed) }

// Check validates finite junction elevations (m) and demands (m^3/s), at least
// one finite fixed head (m), and at least one valid pipe. InvalidInputError
// names junctions, fixed, or pipes in that order. Connectivity is not checked.
func (n Network[T]) Check() error {
	for _, j := range n.Junctions {
		if !isFinite(j.Elevation) || !isFinite(j.Demand) {
			return &InvalidInputError{"junctions", "elevation and demand must be finite"}
		}
	}
	const fixedReason = "must hold at least one node, each with a finite head"
	if len(n.Fixed) == 0 {
		return &InvalidInputError{"fixed", fixedReason}
	}
	for _, f := range n.Fixed {
		if !isFinite(f.Head) {
			return &InvalidInputError{"fixed", fixedReason}
		}
	}
	const pipeReason = "must hold at least one pipe; nodes in range and different; length, diameter, roughness > 0; minor_loss >= 0"
	if len(n.Pipes) == 0 {
		return &InvalidInputError{"pipes", pipeReason}
	}
	for _, p := range n.Pipes {
		if !validModelPipe(p, n.Nodes()) {
			return &InvalidInputError{"pipes", pipeReason}
		}
	}
	return nil
}

func validModelPipe[T Float](p Pipe[T], nodes int) bool {
	return p.Start >= 0 && p.End >= 0 && p.Start < nodes && p.End < nodes && p.Start != p.End &&
		checkPositive("pipes", p.Length) == nil && checkPositive("pipes", p.Diameter) == nil &&
		checkPositive("pipes", p.Roughness) == nil && checkNonNegative("pipes", p.MinorLoss) == nil
}

// Options controls iteration: sum(abs(flow change)) <= Tolerance * sum(abs(flow)).
// Tolerance and MaxIterations are dimensionless; Check reports invalid ranges.
type Options[T Float] struct {
	Tolerance     T
	MaxIterations int
}

// OptionsStandard returns Tolerance = sqrt(epsilon of T), MaxIterations = 100.
// These dimensionless defaults require no validation and produce no errors.
func OptionsStandard[T Float]() Options[T] {
	return Options[T]{Tolerance: sqrt(epsilon[T]()), MaxIterations: 100}
}

// Check requires finite Tolerance > 0 and MaxIterations >= 1 (dimensionless).
// It returns InvalidInputError naming options if either condition fails.
func (o Options[T]) Check() error {
	if checkPositive("options", o.Tolerance) == nil && o.MaxIterations > 0 {
		return nil
	}
	return &InvalidInputError{"options", "tolerance must be finite and > 0, max_iterations >= 1"}
}

// Stats records Iterations (linear solves) and Change (last relative flow change),
// both dimensionless. It stores results without validation or errors.
type Stats[T Float] struct {
	Iterations int
	Change     T
}

// WorkLen returns junctions * (junctions + 1) + 2 * pipes scratch entries,
// including closed pipes. Counts are dimensionless, nonnegative, and must fit
// the expression in int; it does not validate counts or return errors.
func WorkLen(junctions, pipes int) int { return junctions*(junctions+1) + 2*pipes }

// CheckSlices requires work length >= WorkLen, heads length == junction count,
// and flows length == pipe count, including closed pipes. Heads are in m and
// flows in m^3/s; contents and model validity are not checked. InvalidInputError
// names work, heads, or flows in that order. net must be non-nil.
func CheckSlices[T Float](net *Network[T], work, heads, flows []T) error {
	if len(work) < WorkLen(len(net.Junctions), len(net.Pipes)) {
		return &InvalidInputError{"work", "must hold at least work_len values"}
	}
	if len(heads) != len(net.Junctions) {
		return &InvalidInputError{"heads", "must hold one value per junction"}
	}
	if len(flows) != len(net.Pipes) {
		return &InvalidInputError{"flows", "must hold one value per pipe"}
	}
	return nil
}
