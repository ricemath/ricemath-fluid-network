package fluidnetwork

// HazenWilliamsLossRhw returns [h, dh/dq], h = 10.67 L |q|^1.852/(C^1.852 d^4.87) with the sign of q; SI units m, m^3/s.
// Errors: InvalidInputError (finite q, positive finite length, diameter, c, in order); NoValueError (nonfinite result).
func HazenWilliamsLossRhw[T Float](q, length, diameter, c T) ([2]T, error) {
	n := T(1.852)
	r := T(10.67) * length / T(powf(c, n)*powf(diameter, T(4.87)))
	h := r * powf(abs(q), n)
	g := n * r * powf(abs(q), n-1)
	if q < 0 {
		h = -h
	}
	return checkedValues([2]T{h, g}, checkFinite("q", q), firstError(checkPositive("length", length), checkPositive("diameter", diameter), checkPositive("c", c)))
}

// DarcyWeisbachLossCw returns [h, dh/dq], h = f (L/d) v |v|/(2g); laminar 64/Re through Re 2000, linear blend to 4000, Colebrook-White above; SI units m, m^3/s, m^2/s.
// Errors: InvalidInputError (finite q, positive length, diameter, nonnegative roughness, positive viscosity, all finite); NoConvergenceError (friction equation); NoValueError (nonfinite result).
func DarcyWeisbachLossCw[T Float](q, length, diameter, roughness, viscosity T) ([2]T, error) {
	re, reErr := Reynolds(q, diameter, viscosity)
	if err := firstError(checkFinite("q", q), checkPositive("length", length), checkPositive("diameter", diameter), checkNonNegative("roughness", roughness), checkPositive("viscosity", viscosity), reErr); err != nil {
		return [2]T{}, err
	}
	w, a := length/diameter, area(diameter)
	const lo, hi = 2000, 4000
	if re <= lo {
		g := 32 * viscosity * w / (T(gravity) * diameter * a)
		return values([2]T{g * q, g})
	}
	rel := roughness / diameter
	var f, s T
	if re >= hi {
		cw, err := ColebrookFrictionFactor(re, rel)
		if err != nil {
			return [2]T{}, err
		}
		f, s = cw[0], cw[1]
	} else {
		cw, err := ColebrookFrictionFactor(T(hi), rel)
		if err != nil {
			return [2]T{}, err
		}
		f0 := T(64) / lo
		s = (cw[0] - f0) / (hi - lo)
		f = f0 + s*(re-lo)
	}
	v := q / a
	h := f * w * (v * abs(v)) / (2 * T(gravity))
	g := w * abs(v) / (2 * T(gravity) * a) * (2*f + re*s)
	return values([2]T{h, g})
}
