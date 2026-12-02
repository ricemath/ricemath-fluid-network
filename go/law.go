package fluidnetwork

// LawKind selects a dimensionless major loss formula; PipeLoss rejects unknown kinds.
type LawKind int

// Major loss formulas; pipe roughness supplies C, absolute roughness, or n.
const (
	LawHazenWilliams LawKind = iota
	LawDarcyWeisbach
	LawChezyManning
)

// Law selects a major loss formula. Viscosity is in m²/s and only used by Darcy-Weisbach.
// PipeLoss checks a positive finite viscosity before pipe fields and flow.
type Law[T Float] struct {
	Kind      LawKind
	Viscosity T
}

// HazenWilliams constructs the C-based law, h = L (|q|/B)^(1/0.54) sign(q).
// SI units are used by PipeLoss; construction has no errors.
func HazenWilliams[T Float]() Law[T] { return Law[T]{Kind: LawHazenWilliams} }

// DarcyWeisbach constructs h = f L v |v|/(2gd), with viscosity in m²/s.
// Construction has no errors; PipeLoss validates viscosity.
func DarcyWeisbach[T Float](viscosity T) Law[T] {
	return Law[T]{Kind: LawDarcyWeisbach, Viscosity: viscosity}
}

// ChezyManning constructs h = L n² q |q|/(A² R^(4/3)).
// SI units are used by PipeLoss; construction has no errors.
func ChezyManning[T Float]() Law[T] { return Law[T]{Kind: LawChezyManning} }

// PipeLoss returns [h, dh/dq] for the selected major law plus k v |v|/(2g).
// SI units: q in m³/s, lengths/head in m. Topology and Open are ignored.
// Errors: InvalidInputError names law (kind or viscosity), pipe (nil, nonpositive
// finite length/diameter/roughness or negative/nonfinite minor loss), then q
// (nonfinite), in order. NoValueError means a nonfinite component or sum.
func PipeLoss[T Float](law Law[T], pipe *Pipe[T], q T) ([2]T, error) {
	if law.Kind < LawHazenWilliams || law.Kind > LawChezyManning {
		return [2]T{}, &InvalidInputError{"law", "unknown kind"}
	}
	if law.Kind == LawDarcyWeisbach {
		if err := checkPositive("law", law.Viscosity); err != nil {
			return [2]T{}, err
		}
	}
	if pipe == nil {
		return [2]T{}, &InvalidInputError{"pipe", "must not be nil"}
	}
	if err := firstError(checkPositive("pipe", pipe.Length), checkPositive("pipe", pipe.Diameter), checkPositive("pipe", pipe.Roughness), checkNonNegative("pipe", pipe.MinorLoss), checkFinite("q", q)); err != nil {
		return [2]T{}, err
	}
	var v [2]T
	var err error
	switch law.Kind {
	case LawHazenWilliams:
		v, err = HazenWilliamsLoss(q, pipe.Length, pipe.Diameter, pipe.Roughness)
	case LawDarcyWeisbach:
		v, err = DarcyWeisbachLoss(q, pipe.Length, pipe.Diameter, pipe.Roughness, law.Viscosity)
	case LawChezyManning:
		v, err = ManningLoss(q, pipe.Length, pipe.Diameter, pipe.Roughness)
	}
	if err != nil {
		return [2]T{}, err
	}
	if pipe.MinorLoss > 0 {
		m, e := MinorLoss(q, pipe.Diameter, pipe.MinorLoss)
		if e != nil {
			return [2]T{}, e
		}
		return values([2]T{v[0] + m[0], v[1] + m[1]})
	}
	return v, nil
}
