package fluidnetwork

import "math"

const (
	hwExponent = 1.0 / 0.54
	gravity    = 9.80665
)

func area[T Float](d T) T { return T(math.Pi) * d * d / 4 }
func scalarValue[T Float](v T) (T, error) {
	_, err := values([2]T{v, 0})
	if err != nil {
		return 0, err
	}
	return v, nil
}

func hwBase[T Float](length, diameter, c T) (T, error) {
	if err := checkPositive("length", length); err != nil {
		return 0, err
	}
	if err := checkPositive("diameter", diameter); err != nil {
		return 0, err
	}
	if err := checkPositive("c", c); err != nil {
		return 0, err
	}
	r := powf(diameter/4, T(0.63))
	return T(0.849) * c * area(diameter) * r, nil
}

// HazenWilliamsResistance returns r = L/B^n, B = 0.849 C A (d/4)^0.63,
// n = 1/0.54. Length and diameter are in m; r is in s^n/m^(3n-1).
// InvalidInputError names length, diameter, then c for nonpositive or nonfinite
// inputs. NoValueError indicates a nonfinite result.
func HazenWilliamsResistance[T Float](length, diameter, c T) (T, error) {
	b, err := hwBase(length, diameter, c)
	if err != nil {
		return 0, err
	}
	return scalarValue(length / powf(b, T(hwExponent)))
}

// HazenWilliamsLoss returns [h, dh/dq], h = L (|q|/B)^n sign(q),
// B = 0.849 C A (d/4)^0.63, n = 1/0.54. Flow is in m^3/s, lengths and h in m.
// InvalidInputError names nonfinite q, then nonpositive or nonfinite length,
// diameter or c in that order. NoValueError indicates a nonfinite result.
func HazenWilliamsLoss[T Float](q, length, diameter, c T) ([2]T, error) {
	if err := checkFinite("q", q); err != nil {
		return [2]T{}, err
	}
	b, err := hwBase(length, diameter, c)
	if err != nil {
		return [2]T{}, err
	}
	n := T(hwExponent)
	x := abs(q) / b
	t := powf(x, n-1)
	h := length * T(t*x)
	g := n * T(length*t) / b
	if q < 0 {
		h = -h
	}
	return values([2]T{h, g})
}
