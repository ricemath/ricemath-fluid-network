package fluidnetwork

// Float helpers. Go has no Float trait with methods, so these wrappers play
// the part of the Rust trait. Exact or correctly rounded, also for float32
// (computed in float64 and rounded once): abs, floor and sqrt. Other
// algorithms than the libm of the Rust crate (for float32 they are computed
// in float64 and rounded once): powf, ln, ln1p, log10 and exp. Results agree
// with the Rust within the tolerances of the fixture rows.

import "math"

// is32 reports whether T is a 32-bit type.
func is32[T Float]() bool {
	v := 16777217.0
	return T(v) == T(16777216.0)
}

// epsilon is the distance from 1 to the next larger value of T.
func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](math.Ldexp(1, -23))
	}
	return fromF64[T](math.Ldexp(1, -52))
}

// fromF64 is the value of T nearest to v.
func fromF64[T Float](v float64) T { return T(v) }

// isFinite reports whether x is neither infinite nor NaN.
func isFinite[T Float](x T) bool {
	v := float64(x)
	return !math.IsInf(v, 0) && !math.IsNaN(v)
}

func abs[T Float](x T) T            { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T           { return T(math.Sqrt(float64(x))) }
func powf[T Float](x, y T) T        { return T(math.Pow(float64(x), float64(y))) }
func ln[T Float](x T) T             { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T           { return T(math.Log1p(float64(x))) }
func log10[T Float](x T) T          { return T(math.Log10(float64(x))) }
func exp[T Float](x T) T            { return T(math.Exp(float64(x))) }
func floor[T Float](x T) T          { return T(math.Floor(float64(x))) }

// checkPositive checks that v is finite and greater than 0.
func checkPositive[T Float](name string, v T) error {
	if isFinite(v) && v > 0 {
		return nil
	}
	return &InvalidInputError{name, "must be finite and greater than 0"}
}

// checkNonNegative checks that v is finite and not less than 0.
func checkNonNegative[T Float](name string, v T) error {
	if isFinite(v) && v >= 0 {
		return nil
	}
	return &InvalidInputError{name, "must be finite and not less than 0"}
}

// checkFinite checks that v is finite.
func checkFinite[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return &InvalidInputError{name, "must be finite"}
}

// values returns v when every value is finite, else a NoValueError.
func values[T Float](v [2]T) ([2]T, error) {
	if isFinite(v[0]) && isFinite(v[1]) {
		return v, nil
	}
	return [2]T{}, &NoValueError{"a result is not a finite value of the type"}
}
