package fluidnetwork

// Uncertain forms of the power-law head loss functions: Hazen-Williams
// (resistance, loss and the 10.67 form), Manning and minor loss.

import "math"

var (
	hwNames  = []string{"q", "length", "diameter", "c"}
	hwrNames = []string{"length", "diameter", "c"}
	hwLo     = []float64{noLimit, 0, 0, 0}
	hwExps   = []float64{hwExponent, 1, -hwExponent * (2 + 0.63), -hwExponent}

	rhwExps     = []float64{1.852, 1, -4.87, -1.852}
	manningExps = []float64{2, 1, -16.0 / 3.0, 2}
	manningName = []string{"q", "length", "diameter", "n"}
	minorNames  = []string{"q", "diameter", "k"}
	minorLo     = []float64{noLimit, 0, 0}
)

func uncertainPair[T Float](p [2]Propagated[T], err error) ([2]Uncertain[T], error) {
	return [2]Uncertain[T]{p[0].Uncertain(), p[1].Uncertain()}, err
}

func fromMeasured[T Float](m ...Measured[T]) (x, sd []T) {
	x, sd = make([]T, len(m)), make([]T, len(m))
	for i, v := range m {
		x[i], sd[i] = v.Value, v.StdDev
	}
	return x, sd
}

func lawPair[T Float](plain [2]T, err error, l law[T]) ([2]Propagated[T], error) {
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	return powerPair(plain, l)
}

func lawInputs[T Float](n int, x, sd []T) error {
	if len(x) != n || len(sd) != n {
		return &InvalidInputError{Name: "length", Reason: "the slices differ in length"}
	}
	return nil
}

func hwResistanceCore[T Float](x, sd []T, corr [][]T, full bool) (Propagated[T], error) {
	plain, err := HazenWilliamsResistance(x[0], x[1], x[2])
	if err != nil {
		return Propagated[T]{}, err
	}
	return powerSingle(plain, law[T]{x: x, sd: sd, corr: corr, names: hwrNames, lo: hwLo[1:], exps: hwExps[1:], full: full})
}

// HazenWilliamsResistanceU is HazenWilliamsResistance with a Measured for each input.
func HazenWilliamsResistanceU[T Float](length, diameter, c Measured[T]) (Uncertain[T], error) {
	x, sd := fromMeasured(length, diameter, c)
	p, err := hwResistanceCore(x, sd, nil, false)
	return p.Uncertain(), err
}

// HazenWilliamsResistancePropagate gives the full gradient; corr nil means identity.
func HazenWilliamsResistancePropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := lawInputs(3, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	return hwResistanceCore(x, stdDev, corr, true)
}

// HazenWilliamsLossU is HazenWilliamsLoss with a Measured for each input.
func HazenWilliamsLossU[T Float](q, length, diameter, c Measured[T]) ([2]Uncertain[T], error) {
	x, sd := fromMeasured(q, length, diameter, c)
	plain, err := HazenWilliamsLoss(x[0], x[1], x[2], x[3])
	return uncertainPair(lawPair(plain, err, law[T]{x: x, sd: sd, names: hwNames, lo: hwLo, exps: hwExps}))
}

// HazenWilliamsLossPropagate gives the full gradients; corr nil means identity.
func HazenWilliamsLossPropagate[T Float](x, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	if err := lawInputs(4, x, stdDev); err != nil {
		return [2]Propagated[T]{}, err
	}
	plain, err := HazenWilliamsLoss(x[0], x[1], x[2], x[3])
	return lawPair(plain, err, law[T]{x: x, sd: stdDev, corr: corr, names: hwNames, lo: hwLo, exps: hwExps, full: true})
}

// HazenWilliamsLossRhwU is HazenWilliamsLossRhw with a Measured for each input.
func HazenWilliamsLossRhwU[T Float](q, length, diameter, c Measured[T]) ([2]Uncertain[T], error) {
	x, sd := fromMeasured(q, length, diameter, c)
	plain, err := HazenWilliamsLossRhw(x[0], x[1], x[2], x[3])
	return uncertainPair(lawPair(plain, err, law[T]{x: x, sd: sd, names: hwNames, lo: hwLo, exps: rhwExps}))
}

// HazenWilliamsLossRhwPropagate gives the full gradients; corr nil means identity.
func HazenWilliamsLossRhwPropagate[T Float](x, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	if err := lawInputs(4, x, stdDev); err != nil {
		return [2]Propagated[T]{}, err
	}
	plain, err := HazenWilliamsLossRhw(x[0], x[1], x[2], x[3])
	return lawPair(plain, err, law[T]{x: x, sd: stdDev, corr: corr, names: hwNames, lo: hwLo, exps: rhwExps, full: true})
}

// ManningLossU is ManningLoss with a Measured for each input.
func ManningLossU[T Float](q, length, diameter, n Measured[T]) ([2]Uncertain[T], error) {
	x, sd := fromMeasured(q, length, diameter, n)
	plain, err := ManningLoss(x[0], x[1], x[2], x[3])
	return uncertainPair(lawPair(plain, err, law[T]{x: x, sd: sd, names: manningName, lo: hwLo, exps: manningExps}))
}

// ManningLossPropagate gives the full gradients; corr nil means identity.
func ManningLossPropagate[T Float](x, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	if err := lawInputs(4, x, stdDev); err != nil {
		return [2]Propagated[T]{}, err
	}
	plain, err := ManningLoss(x[0], x[1], x[2], x[3])
	return lawPair(plain, err, law[T]{x: x, sd: stdDev, corr: corr, names: manningName, lo: hwLo, exps: manningExps, full: true})
}

func minorCore[T Float](x, sd []T, corr [][]T, full bool) ([2]Propagated[T], error) {
	plain, err := MinorLoss(x[0], x[1], x[2])
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	s, r, err := law[T]{x: x, sd: sd, corr: corr, names: minorNames, lo: minorLo, exps: []float64{1, 1, 1}}.prepare()
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	q, d, k := s[0].x, s[1].x, s[2].x
	a := float64(area(T(d)))
	v := q / a
	h, g := float64(plain[0]), float64(plain[1])
	dh := []float64{g, -4 * h / d, v * math.Abs(v) / (2 * gravity)}
	var dg0 float64
	switch {
	case k == 0:
		dg0 = 0
	case q == 0:
		dg0 = math.NaN()
	default:
		dg0 = k * math.Copysign(1, v) / (gravity * a * a)
	}
	dg := []float64{dg0, -4 * g / d, math.Abs(v) / (gravity * a)}
	near := s[0].u > 0 && math.Abs(q) <= 2*s[0].u
	var outH, outG Propagated[T]
	if near {
		other := []float64{dh[0], -dh[1], -dh[2]}
		outH = combine(plain[0], s, r, [][]float64{dh, other}, 0, "q", full)
	} else {
		outH = combine(plain[0], s, r, [][]float64{dh}, 0, "q", full)
	}
	if near && k > 0 {
		outG = unavailable[T]("the slope depends on the direction near q = 0", "q")
	} else {
		outG = combine(plain[1], s, r, [][]float64{dg}, 0, "q", full)
	}
	return pairOutputs(outH, outG)
}

// MinorLossU is MinorLoss with a Measured for each input.
func MinorLossU[T Float](q, diameter, k Measured[T]) ([2]Uncertain[T], error) {
	x, sd := fromMeasured(q, diameter, k)
	return uncertainPair(minorCore(x, sd, nil, false))
}

// MinorLossPropagate gives the full gradients; corr nil means identity.
func MinorLossPropagate[T Float](x, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	if err := lawInputs(3, x, stdDev); err != nil {
		return [2]Propagated[T]{}, err
	}
	return minorCore(x, stdDev, corr, true)
}
