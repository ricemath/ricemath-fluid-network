package fluidnetwork

import (
	"cmp"
	"math"
)

const (
	hwExponent = 1.0 / 0.54
	gravity    = 9.80665
)

func area[T Float](d T) T { return T(math.Pi) * d * d / 4 }
func checkedValues[T Float](v [2]T, checks ...error) ([2]T, error) {
	if err := firstError(checks...); err != nil {
		return [2]T{}, err
	}
	return values(v)
}

func scalarValue[T Float](v T, checks ...error) (T, error) {
	r, err := checkedValues([2]T{v, 0}, checks...)
	return r[0], err
}

// HazenWilliamsResistance returns r = L/B^n, B = 0.849 C A (d/4)^0.63, n = 1/0.54; lengths in m, r in s^n/m^(3n-1).
// Errors: InvalidInputError (positive finite length, diameter, c, in order); NoValueError (nonfinite result).
func HazenWilliamsResistance[T Float](length, diameter, c T) (T, error) {
	return scalarValue(length/powf((T(0.849)*c*area(diameter)*powf(diameter/4, T(0.63))), T(hwExponent)), firstError(checkPositive("length", length), checkPositive("diameter", diameter), checkPositive("c", c)))
}

// HazenWilliamsLoss returns [h, dh/dq], h = L (|q|/B)^n sign(q), B = 0.849 C A (d/4)^0.63, n = 1/0.54; SI lengths/head in m, q in m^3/s.
// Errors: InvalidInputError (finite q, positive finite length, diameter, c, in order); NoValueError (nonfinite result).
func HazenWilliamsLoss[T Float](q, length, diameter, c T) ([2]T, error) {
	b := (T(0.849) * c * area(diameter) * powf(diameter/4, T(0.63)))
	n, x := T(hwExponent), abs(q)/b
	t := powf(x, n-1)
	h, g := length*T(t*x), n*T(length*t)/b
	if q < 0 {
		h = -h
	}
	return checkedValues([2]T{h, g}, checkFinite("q", q), firstError(checkPositive("length", length), checkPositive("diameter", diameter), checkPositive("c", c)))
}

func firstError(checks ...error) error { return cmp.Or(checks...) }
