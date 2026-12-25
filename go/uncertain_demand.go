package fluidnetwork

// Uncertain forms of the demand functions: emitter flow and pressure-driven demand.

import "math"

var (
	emitterNames = []string{"coefficient", "exponent", "pressure"}
	emitterLo    = []float64{0, 0, noLimit}
	demandNames  = []string{"required", "p_min", "p_required", "pressure", "exponent"}
	demandLo     = []float64{0, noLimit, noLimit, noLimit, 0}
)

// mulZero is the product, with 0 when a factor is 0 (the limit of a vanishing factor times a growing one).
func mulZero(a, b float64) float64 {
	if a == 0 || b == 0 {
		return 0
	}
	return a * b
}

// emitterRight gives the values and gradients of the emitter above the seam (pressure >= 0).
func emitterRight(c, g, p float64) (vals [2]float64, grads [2][]float64) {
	t := math.Pow(p, g-1)
	s := mulZero(mulZero(g, c), t)
	q := 0.0
	if p != 0 {
		q = c * (t * p)
	}
	dq0 := 0.0
	if p != 0 {
		dq0 = math.Pow(p, g)
	}
	dq := []float64{dq0, mulZero(q, math.Log(p)), s}
	ds := []float64{
		mulZero(g, t),
		mulZero(mulZero(c, t), 1+g*math.Log(p)),
		mulZero(mulZero(g*(g-1), c), math.Pow(p, g-2)),
	}
	return [2]float64{q, s}, [2][]float64{dq, ds}
}

func emitterCore[T Float](x, sd []T, corr [][]T, full bool) ([2]Propagated[T], error) {
	plain, err := EmitterFlow(x[0], x[1], x[2])
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	s, err := makeSpecs(emitterNames, x, sd, emitterLo)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	r, err := makeCorr(corr, 3)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	c, e, p, up := s[0].x, s[1].x, s[2].x, s[2].u
	near := up > 0 && math.Abs(p) <= 2*up
	right := [2][]float64{make([]float64, 3), make([]float64, 3)}
	if p > 0 {
		_, right = emitterRight(c, e, p)
	}
	seamVals, seamGrads := emitterRight(c, e, 0)
	var out [2]Propagated[T]
	for k := range out {
		if near {
			other := make([]float64, 3)
			if p <= 0 {
				other = seamGrads[k]
			}
			out[k] = combine(plain[k], s, r, [][]float64{right[k], other}, math.Abs(seamVals[k]), "pressure", full)
		} else {
			out[k] = combine(plain[k], s, r, [][]float64{right[k]}, 0, "pressure", full)
		}
	}
	return pairOutputs(out[0], out[1])
}

// EmitterFlowU is EmitterFlow with a Measured for each input.
func EmitterFlowU[T Float](coefficient, exponent, pressure Measured[T]) ([2]Uncertain[T], error) {
	x, sd := fromMeasured(coefficient, exponent, pressure)
	return uncertainPair(emitterCore(x, sd, nil, false))
}

// EmitterFlowPropagate gives the full gradients; corr nil means identity.
func EmitterFlowPropagate[T Float](x, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	if err := lawInputs(3, x, stdDev); err != nil {
		return [2]Propagated[T]{}, err
	}
	return emitterCore(x, stdDev, corr, true)
}

// demandMid gives the values and gradients of the middle region of PressureDemand at pressure p.
func demandMid(r, g, pmin, pre, p float64) (vals [2]float64, grads [2][]float64) {
	w := pre - pmin
	x := (p - pmin) / w
	t := math.Pow(x, g-1)
	q := mulZero(r, mulZero(t, x))
	s := mulZero(mulZero(g, r), t) / w
	dx := []float64{0, (x - 1) / w, -x / w, 1 / w, 0}
	dw := []float64{0, 1 / (w * w), -1 / (w * w), 0, 0}
	lx := math.Log(x)
	t2 := math.Pow(x, g-2)
	gq, gs := make([]float64, 5), make([]float64, 5)
	for i := range gq {
		gq[i] = mulZero(mulZero(g, r), mulZero(t, dx[i]))
		gs[i] = mulZero(mulZero(g*(g-1), r), mulZero(t2, dx[i]))/w + mulZero(mulZero(g, r), mulZero(t, dw[i]))
	}
	gq[0] += math.Pow(x, g)
	gs[0] += mulZero(g, t) / w
	gq[4] += mulZero(q, lx)
	gs[4] += mulZero(mulZero(r, t)/w, 1+g*lx)
	return [2]float64{q, s}, [2][]float64{gq, gs}
}

func demandCore[T Float](x, sd []T, corr [][]T, full bool) ([2]Propagated[T], error) {
	plain, err := PressureDemand(x[0], x[1], x[2], x[3], x[4])
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	s, err := makeSpecs(demandNames, x, sd, demandLo)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	r, err := makeCorr(corr, 5)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	req, pmin, pre, p, g := s[0].x, s[1].x, s[2].x, s[3].x, s[4].x
	diffSd := func(a, b int) float64 {
		v := s[a].u*s[a].u + s[b].u*s[b].u - 2*r[a][b]*s[a].u*s[b].u
		if v > 0 {
			return math.Sqrt(v)
		}
		return 0
	}
	sdm, sdx := diffSd(3, 1), diffSd(3, 2)
	nearMin := sdm > 0 && math.Abs(p-pmin) <= 2*sdm
	nearMax := sdx > 0 && math.Abs(p-pre) <= 2*sdx
	zero := func() []float64 { return make([]float64, 5) }
	low := [2][]float64{zero(), zero()}
	highG := [2][]float64{zero(), zero()}
	highG[0][0] = 1
	high := [2]float64{req, 0}
	mid := func(at float64) ([2]float64, [2][]float64) { return demandMid(req, g, pmin, pre, at) }
	_, midG := mid(math.Min(math.Max(p, pmin), pre))
	regions := demandRegions(p, pmin, pre, nearMin, nearMax)
	pick := demandPick(low, midG, highG)
	step, seam := demandSteps(nearMin, nearMax, high, mid, pmin, pre)
	var out [2]Propagated[T]
	for k := range out {
		sides := make([][]float64, len(regions))
		for i, reg := range regions {
			sides[i] = pick(reg)[k]
		}
		out[k] = combine(plain[k], s, r, sides, step[k], seam, full)
	}
	return pairOutputs(out[0], out[1])
}

// PressureDemandU is PressureDemand with a Measured for each input.
func PressureDemandU[T Float](required, pMin, pRequired, pressure, exponent Measured[T]) ([2]Uncertain[T], error) {
	x, sd := fromMeasured(required, pMin, pRequired, pressure, exponent)
	return uncertainPair(demandCore(x, sd, nil, false))
}

// PressureDemandPropagate gives the full gradients; corr nil means identity.
func PressureDemandPropagate[T Float](x, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	if err := lawInputs(5, x, stdDev); err != nil {
		return [2]Propagated[T]{}, err
	}
	return demandCore(x, stdDev, corr, true)
}

// demandSteps gives the largest step of each output across the near seams, and the seam name.
func demandSteps(nearMin, nearMax bool, high [2]float64, mid func(float64) ([2]float64, [2][]float64), pmin, pre float64) (step [2]float64, seam string) {
	if nearMin {
		m, _ := mid(pmin)
		for k := range step {
			step[k] = math.Max(step[k], math.Abs(m[k]))
		}
	}
	if nearMax {
		m, _ := mid(pre)
		for k := range step {
			step[k] = math.Max(step[k], math.Abs(high[k]-m[k]))
		}
	}
	seam = "p_required"
	if nearMin {
		seam = "p_min"
	}
	return step, seam
}

// demandRegions lists the regions (0 low, 1 middle, 2 high): the nominal one first, then
// the others that a near seam brings in.
func demandRegions(p, pmin, pre float64, nearMin, nearMax bool) []int {
	nominal := 1
	if p <= pmin {
		nominal = 0
	} else if p >= pre {
		nominal = 2
	}
	regions := []int{nominal}
	for k, want := range []bool{nearMin, nearMin || nearMax, nearMax} {
		if want && k != nominal {
			regions = append(regions, k)
		}
	}
	return regions
}

// demandPick gives the gradients of the region k.
func demandPick(low, mid, high [2][]float64) func(int) [2][]float64 {
	return func(k int) [2][]float64 {
		switch k {
		case 0:
			return low
		case 1:
			return mid
		}
		return high
	}
}
