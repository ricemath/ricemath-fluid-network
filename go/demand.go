package fluidnetwork

// EmitterFlow returns the flow of an emitter and its derivative by the
// pressure head, [q, dq/dp]: q = coefficient * pressure^exponent for
// pressure > 0, else 0. With t = pressure^(exponent-1) the value is
// coefficient*(t*pressure) and the slope is exponent*coefficient*t.
// Pressures are heads in m; flows are in m^3/s; coefficient is in m^3/s at
// 1 m of head.
//
// It returns an InvalidInputError for coefficient (not finite or below 0),
// exponent (not finite or not above 0) or pressure (not finite), checked in
// that order, and a NoValueError when a result is not finite in T.
func EmitterFlow[T Float](coefficient, exponent, pressure T) ([2]T, error) {
	if err := checkNonNegative("coefficient", coefficient); err != nil {
		return [2]T{}, err
	}
	if err := checkPositive("exponent", exponent); err != nil {
		return [2]T{}, err
	}
	if err := checkFinite("pressure", pressure); err != nil {
		return [2]T{}, err
	}
	if pressure <= 0 {
		return values([2]T{0, 0})
	}
	t := powf(pressure, exponent-1)
	return values([2]T{coefficient * T(t*pressure), T(exponent*coefficient) * t})
}

// PressureDemand returns the pressure-driven demand of a junction and its
// derivative, [q, dq/dp]: q = 0 for pressure <= pMin, q = required for
// pressure >= pRequired, else required*x^exponent with
// x = (pressure-pMin)/(pRequired-pMin). With w = pRequired-pMin and
// t = x^(exponent-1) the value is required*(t*x) and the slope is
// exponent*required*t/w. Pressures are heads in m; flows are in m^3/s.
//
// It returns an InvalidInputError for required (not finite or below 0), pMin,
// pRequired or pressure (not finite), pRequired (not above pMin) or exponent
// (not finite or not above 0), and a NoValueError when a result is not
// finite in T.
func PressureDemand[T Float](required, pMin, pRequired, pressure, exponent T) ([2]T, error) {
	if err := checkNonNegative("required", required); err != nil {
		return [2]T{}, err
	}
	if err := checkFinite("p_min", pMin); err != nil {
		return [2]T{}, err
	}
	if err := checkFinite("p_required", pRequired); err != nil {
		return [2]T{}, err
	}
	if pRequired <= pMin {
		return [2]T{}, &InvalidInputError{"p_required", "must be greater than p_min"}
	}
	if err := checkFinite("pressure", pressure); err != nil {
		return [2]T{}, err
	}
	if err := checkPositive("exponent", exponent); err != nil {
		return [2]T{}, err
	}
	if pressure <= pMin {
		return values([2]T{0, 0})
	}
	if pressure >= pRequired {
		return values([2]T{required, 0})
	}
	w := pRequired - pMin
	x := (pressure - pMin) / w
	t := powf(x, exponent-1)
	return values([2]T{required * T(t*x), T(exponent*required) * t / w})
}
