package fluidnetwork

import "math"

var (
	pumpGainNames    = []string{"h0", "r", "c", "speed", "q"}
	pumpInverseNames = []string{"h0", "r", "c", "speed", "head"}
	pumpFiveLo       = []float64{0, 0, 0, 0, 0}
)

func pumpGainCore[T Float](x, sd []T, corr [][]T, full bool) ([2]Propagated[T], error) {
	ph, err := PumpGain([3]T{x[0], x[1], x[2]}, x[3], x[4])
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	s, err := makeSpecs(pumpGainNames, x, sd, pumpFiveLo)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	m, err := makeCorr(corr, 5)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	a, b, e, v, f := s[0].x, s[1].x, s[2].x, s[3].x, s[4].x
	u := math.Pow(v, 2-e)
	qe := math.Pow(f, e)
	qe1 := math.Pow(f, e-1)
	ratio := math.Log(f) - math.Log(v)
	gh := []float64{
		v * v,
		-mulZero(u, qe),
		-mulZero(mulZero(b, u), mulZero(qe, ratio)),
		2*v*a - mulZero(mulZero(b*(2-e), math.Pow(v, 1-e)), qe),
		-mulZero(mulZero(b*e, u), qe1),
	}
	gg := []float64{
		0,
		-mulZero(e*u, qe1),
		-mulZero(mulZero(b, u), mulZero(qe1, 1+e*ratio)),
		-mulZero(mulZero(b*e*(2-e), math.Pow(v, 1-e)), qe1),
		-mulZero(mulZero(e*(e-1), mulZero(b, u)), math.Pow(f, e-2)),
	}
	h := combine(ph[0], s, m, [][]float64{gh}, 0, "q", full)
	g := combine(ph[1], s, m, [][]float64{gg}, 0, "q", full)
	return pairOutputs(h, g)
}

func pumpInverseCore[T Float](x, sd []T, corr [][]T, full bool) ([2]Propagated[T], error) {
	pq, err := PumpFlowAtHead([3]T{x[0], x[1], x[2]}, x[3], x[4])
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	s, err := makeSpecs(pumpInverseNames, x, sd, pumpFiveLo)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	m, err := makeCorr(corr, 5)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	a, b, e, v := s[0].x, s[1].x, s[2].x, s[3].x
	q, g := float64(pq[0]), float64(pq[1])
	d := v*v*a - s[4].x
	dd := []float64{v * v, 0, 0, 2 * v * a, -1}
	lnRatio := math.Log(v) - math.Log(q)
	gq := make([]float64, 5)
	gs := make([]float64, 5)
	for i, di := range dd {
		dq := q * di / (e * d)
		extra := 0.0
		switch i {
		case 1:
			extra = -q / (e * b)
		case 2:
			extra = q * lnRatio / e
		case 3:
			extra = -q * (2 - e) / (e * v)
		}
		dq += extra
		dlnc := 0.0
		if i == 2 {
			dlnc = 1 / e
		}
		gq[i] = dq
		gs[i] = g * (dq/q - dlnc - di/d)
	}
	// The distance to the shutoff, with its standard deviation.
	sdD := math.Sqrt(variance(dd, s, m))
	near := sdD > 0 && d <= 2*sdD
	one := func(plain T, gr []float64) Propagated[T] {
		out := combine(plain, s, m, [][]float64{gr}, 0, "head", full)
		if out.Err == nil && near && out.Warning == nil {
			out.Warning = nearLimit("head")
		}
		return out
	}
	return pairOutputs(one(pq[0], gq), one(pq[1], gs))
}

// PumpGainU is PumpGain with a Measured for each curve entry, the speed and the flow.
func PumpGainU[T Float](curve [3]Measured[T], speed, q Measured[T]) ([2]Uncertain[T], error) {
	x, sd := fromMeasured(curve[0], curve[1], curve[2], speed, q)
	return uncertainPair(pumpGainCore(x, sd, nil, false))
}

// PumpGainPropagate gives the full gradients, in the order h0, r, c, speed, q; corr nil means identity.
func PumpGainPropagate[T Float](x, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	if err := lawInputs(5, x, stdDev); err != nil {
		return [2]Propagated[T]{}, err
	}
	return pumpGainCore(x, stdDev, corr, true)
}

// PumpFlowAtHeadU is PumpFlowAtHead with a Measured for each curve entry, the speed and the head.
func PumpFlowAtHeadU[T Float](curve [3]Measured[T], speed, head Measured[T]) ([2]Uncertain[T], error) {
	x, sd := fromMeasured(curve[0], curve[1], curve[2], speed, head)
	return uncertainPair(pumpInverseCore(x, sd, nil, false))
}

// PumpFlowAtHeadPropagate gives the full gradients, in the order h0, r, c, speed, head; corr nil means identity.
func PumpFlowAtHeadPropagate[T Float](x, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	if err := lawInputs(5, x, stdDev); err != nil {
		return [2]Propagated[T]{}, err
	}
	return pumpInverseCore(x, stdDev, corr, true)
}
