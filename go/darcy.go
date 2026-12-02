package fluidnetwork

import "math"

// Reynolds returns Re = (|q|/A) diameter/viscosity, a dimensionless number.
// Flow is in m^3/s, diameter in m, viscosity in m^2/s. InvalidInputError names
// nonfinite q, then nonpositive or nonfinite diameter or viscosity, in order.
// NoValueError indicates a nonfinite result.
func Reynolds[T Float](q, diameter, viscosity T) (T, error) {
	if err := checkFinite("q", q); err != nil {
		return 0, err
	}
	if err := checkPositive("diameter", diameter); err != nil {
		return 0, err
	}
	if err := checkPositive("viscosity", viscosity); err != nil {
		return 0, err
	}
	v := abs(q) / area(diameter)
	return scalarValue(v * diameter / viscosity)
}

func turbulent[T Float](re, rel T) (T, T) {
	y := T(rel/T(3.7)) + T(T(5.74)/powf(re, T(0.9)))
	l := log10(y)
	f := T(0.25) / (l * l)
	s := T(2.583) * powf(re, T(-1.9)) / (l * l * l * y * T(math.Ln10))
	return f, s
}

func friction[T Float](re, rel T) (T, T) {
	const knot = 2000
	if re <= knot {
		f := 64 / re
		return f, -(f / re)
	}
	if re >= 4000 {
		return turbulent(re, rel)
	}
	f1, s1 := turbulent(T(4000), rel)
	f0 := T(0.032)
	m0 := -f0
	m1 := s1 * knot
	x := (re - knot) / knot
	x2 := x * x
	x3 := x2 * x
	f := T(T(T(2*x3)-T(3*x2))+1) * f0
	f = T(f + T(T(T(x3-T(2*x2))+x)*m0))
	f = T(f + T(T(T(3*x2)-T(2*x3))*f1))
	f = T(f + T(T(x3-x2)*m1))
	s := T(T(6*x2)-T(6*x)) * f0
	s = T(s + T(T(T(T(3*x2)-T(4*x))+1)*m0))
	s = T(s + T(T(T(6*x)-T(6*x2))*f1))
	s = T(s + T(T(T(3*x2)-T(2*x))*m1))
	return f, s / knot
}

// DarcyFrictionFactor returns dimensionless 64/Re through 2000, Swamee-Jain
// 0.25/log10(rel/3.7+5.74/Re^0.9)^2 from 4000, and cubic Hermite between.
// InvalidInputError names nonpositive/nonfinite re, then negative/nonfinite
// rel_roughness. NoValueError indicates a nonfinite result.
func DarcyFrictionFactor[T Float](re, relRoughness T) (T, error) {
	if err := checkPositive("re", re); err != nil {
		return 0, err
	}
	if err := checkNonNegative("rel_roughness", relRoughness); err != nil {
		return 0, err
	}
	f, _ := friction(re, relRoughness)
	return scalarValue(f)
}

// DarcyWeisbachLoss returns [h, dh/dq], h = f (L/d) v |v|/(2g), using
// Hagen-Poiseuille h = 32 viscosity (L/d) q/(g d A) through Re 2000.
// Flow is in m^3/s, length, diameter, roughness and h in m, viscosity in m^2/s.
// InvalidInputError checks finite q, positive length and diameter, nonnegative
// roughness, then positive viscosity. NoValueError indicates nonfinite results.
func DarcyWeisbachLoss[T Float](q, length, diameter, roughness, viscosity T) ([2]T, error) {
	if err := checkFinite("q", q); err != nil {
		return [2]T{}, err
	}
	if err := checkPositive("length", length); err != nil {
		return [2]T{}, err
	}
	if err := checkPositive("diameter", diameter); err != nil {
		return [2]T{}, err
	}
	if err := checkNonNegative("roughness", roughness); err != nil {
		return [2]T{}, err
	}
	if err := checkPositive("viscosity", viscosity); err != nil {
		return [2]T{}, err
	}
	re, err := Reynolds(q, diameter, viscosity)
	if err != nil {
		return [2]T{}, err
	}
	w := length / diameter
	a := area(diameter)
	if re <= 2000 {
		g := 32 * viscosity * w / (T(gravity) * diameter * a)
		return values([2]T{g * q, g})
	}
	f, s := friction(re, roughness/diameter)
	v := q / a
	h := f * w * T(v*abs(v)) / (2 * T(gravity))
	g := w * abs(v) / (2 * T(gravity) * a) * T(T(2*f)+T(re*s))
	return values([2]T{h, g})
}

func relativeRoughness[T Float](rel T) error {
	if !isFinite(rel) || rel < 0 || rel > 1 {
		return &InvalidInputError{"rel_roughness", "must be finite and in [0, 1]"}
	}
	return nil
}

func explicitInputs[T Float](re, rel T) error {
	if err := checkPositive("re", re); err != nil {
		return err
	}
	return relativeRoughness(rel)
}

// ColebrookFrictionFactor returns dimensionless [f, df/dRe] by Newton iteration
// on y + (2/ln(10)) ln(rel/3.7 + 2.51 y/Re) = 0, where y = 1/sqrt(f).
// InvalidInputError names re (finite, >=4000), then rel_roughness (finite, [0,1]).
// NoConvergenceError reports 30 iterations; NoValueError means nonfinite results.
func ColebrookFrictionFactor[T Float](re, relRoughness T) ([2]T, error) {
	if !isFinite(re) || re < 4000 {
		return [2]T{}, &InvalidInputError{"re", "must be finite and at least 4000"}
	}
	if err := relativeRoughness(relRoughness); err != nil {
		return [2]T{}, err
	}
	ac := relRoughness / T(3.7)
	bc := T(2.51) / re
	a := T(2) / T(math.Ln10)
	f0, _ := turbulent(re, relRoughness)
	y := 1 / sqrt(f0)
	limit := 8 * epsilon[T]()
	done := false
	for range 30 {
		w := T(ac + T(bc*y))
		if w <= 0 || math.IsNaN(float64(w)) {
			break
		}
		step := T(y+T(a*ln(w))) / T(1+T(a*bc/w))
		y -= step
		if abs(step) <= limit*abs(y) {
			done = true
			break
		}
	}
	w := T(ac + T(bc*y))
	if !done || w <= 0 || math.IsNaN(float64(w)) || y <= 0 {
		return [2]T{}, &NoConvergenceError{30}
	}
	f := 1 / (y * y)
	s := -(2 * a * bc) / (y * y * re * T(w+T(a*bc)))
	return values([2]T{f, s})
}

// ChurchillFrictionFactor returns dimensionless f = 8 ((8/Re)^12 +
// (a^16+b^16)^(-3/2))^(1/12), a = |2.457 ln(1/((7/Re)^0.9+0.27 rel))|,
// b = 37530/Re, evaluated with logarithmic scaling.
// InvalidInputError checks positive finite re, then finite rel_roughness in [0,1].
// NoValueError indicates a nonfinite result.
func ChurchillFrictionFactor[T Float](re, relRoughness T) (T, error) {
	if err := explicitInputs(re, relRoughness); err != nil {
		return 0, err
	}
	w := T(powf(7/re, T(0.9)) + T(T(0.27)*relRoughness))
	a := abs(T(2.457) * ln(1/w))
	b := 37530 / re
	m, s := b, a
	if a > b {
		m, s = a, b
	}
	v := T(T(-24)*ln(m)) - T(T(1.5)*ln1p(powf(s/m, T(16))))
	u := 12 * T(ln(T(8))-ln(re))
	h, l := v, u
	if u > v {
		h, l = u, v
	}
	return scalarValue(8 * exp(T(h+ln1p(exp(l-h)))/12))
}

// HaalandFrictionFactor returns dimensionless f = 1/t^2,
// t = -1.8 log10((rel/3.7)^1.11 + 6.9/Re).
// InvalidInputError checks positive finite re, then finite rel_roughness in [0,1].
// NoValueError indicates t <= 0 or a nonfinite result.
func HaalandFrictionFactor[T Float](re, relRoughness T) (T, error) {
	if err := explicitInputs(re, relRoughness); err != nil {
		return 0, err
	}
	t := T(-1.8) * log10(T(powf(relRoughness/T(3.7), T(1.11))+T(T(6.9)/re)))
	if t <= 0 {
		return 0, &NoValueError{"Haaland inverse square root must be positive"}
	}
	return scalarValue(1 / (t * t))
}
