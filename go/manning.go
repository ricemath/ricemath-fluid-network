package fluidnetwork

// ManningLoss returns [h, dh/dq], h = L n² q |q|/(A² R^(4/3)), R = d/4.
// SI units: q in m³/s, lengths/head in m, n in s/m^(1/3).
// Errors: InvalidInputError for finite q, positive finite length, diameter, n,
// checked in that order; NoValueError for a nonfinite result.
func ManningLoss[T Float](q, length, diameter, n T) ([2]T, error) {
	if err := firstError(checkFinite("q", q), checkPositive("length", length), checkPositive("diameter", diameter), checkPositive("n", n)); err != nil {
		return [2]T{}, err
	}
	s := area(diameter) * powf(diameter/4, T(2.0/3.0))
	v := n * q / s
	return values([2]T{length * (v * abs(v)), 2 * length * abs(v) * n / s})
}
