package fluidnetwork

// MinorLoss returns [h, dh/dq], h = k v |v|/(2g), v = q/A, A = pi d²/4.
// SI units: q in m³/s, diameter/head in m, k dimensionless.
// Errors: InvalidInputError for finite q, positive finite diameter, nonnegative
// finite k, checked in that order; NoValueError for a nonfinite result.
func MinorLoss[T Float](q, diameter, k T) ([2]T, error) {

	a := area(diameter)
	v := q / a
	return checkedValues([2]T{k * (v * abs(v)) / (2 * T(gravity)), k * abs(v) / (T(gravity) * a)}, checkFinite("q", q), checkPositive("diameter", diameter), checkNonNegative("k", k))
}
