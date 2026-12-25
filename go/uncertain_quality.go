package fluidnetwork

// Uncertain forms of the water quality functions, the one-point pump curve and
// the Darcy-Weisbach loss with the Colebrook factor.

import "math"

var (
	bulkNames = []string{"c0", "k", "time"}
	bulkLo    = []float64{0, noLimit, 0}
	wallNames = []string{"kw", "kf", "radius"}
	zero3Lo   = []float64{0, 0, 0}
	travNames = []string{"length", "diameter", "flow"}
	lagNames  = []string{"c_old", "c_new", "k", "travel_time", "time"}
	lagLo     = []float64{0, 0, noLimit, 0, 0}
	cmixNames = []string{"volume", "conc", "c_in", "inflow", "outflow", "dt"}
	cmixLo    = []float64{0, 0, 0, 0, 0, 0}
	pumpNames = []string{"flow", "head"}
	pumpLo    = []float64{0, 0}
)

// qualityOne prepares the inputs of one scalar function and gives its output
// from the gradient (and the other sides) that grad computes.
func qualityOne[T Float](plain T, names []string, lo []float64, x, sd []T, corr [][]T, full bool,
	grad func(s []spec, r [][]float64) (sides [][]float64, step float64, seam string),
) (Propagated[T], error) {
	s, err := makeSpecs(names, x, sd, lo)
	if err != nil {
		return Propagated[T]{}, err
	}
	r, err := makeCorr(corr, len(s))
	if err != nil {
		return Propagated[T]{}, err
	}
	sides, step, seam := grad(s, r)
	return singleOutput(combine(plain, s, r, sides, step, seam, full))
}

func bulkDecayCore[T Float](x, sd []T, corr [][]T, full bool) (Propagated[T], error) {
	c, err := BulkDecay(x[0], x[1], x[2])
	if err != nil {
		return Propagated[T]{}, err
	}
	return qualityOne(c, bulkNames, bulkLo, x, sd, corr, full, func(s []spec, _ [][]float64) ([][]float64, float64, string) {
		k, t, cv := s[1].x, s[2].x, float64(c)
		return [][]float64{{math.Exp(-(k * t)), -(t * cv), -(k * cv)}}, 0, "time"
	})
}

// BulkDecayU is BulkDecay with a Measured for each input.
func BulkDecayU[T Float](c0, k, time Measured[T]) (Uncertain[T], error) {
	x, sd := fromMeasured(c0, k, time)
	p, err := bulkDecayCore(x, sd, nil, false)
	return p.Uncertain(), err
}

// BulkDecayPropagate gives the full gradient; corr nil means identity.
func BulkDecayPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := lawInputs(3, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	return bulkDecayCore(x, stdDev, corr, true)
}

func wallRateCore[T Float](x, sd []T, corr [][]T, full bool) (Propagated[T], error) {
	v, err := WallRateFirstOrder(x[0], x[1], x[2])
	if err != nil {
		return Propagated[T]{}, err
	}
	return qualityOne(v, wallNames, zero3Lo, x, sd, corr, full, func(s []spec, _ [][]float64) ([][]float64, float64, string) {
		kw, kf, rad := s[0].x, s[1].x, s[2].x
		sum := kw + kf
		return [][]float64{{2 * kf * kf / (rad * sum * sum), 2 * kw * kw / (rad * sum * sum), -float64(v) / rad}}, 0, "kw"
	})
}

// WallRateFirstOrderU is WallRateFirstOrder with a Measured for each input.
func WallRateFirstOrderU[T Float](kw, kf, radius Measured[T]) (Uncertain[T], error) {
	x, sd := fromMeasured(kw, kf, radius)
	p, err := wallRateCore(x, sd, nil, false)
	return p.Uncertain(), err
}

// WallRateFirstOrderPropagate gives the full gradient; corr nil means identity.
func WallRateFirstOrderPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := lawInputs(3, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	return wallRateCore(x, stdDev, corr, true)
}

func travelTimeCore[T Float](x, sd []T, corr [][]T, full bool) (Propagated[T], error) {
	v, err := PipeTravelTime(x[0], x[1], x[2])
	if err != nil {
		return Propagated[T]{}, err
	}
	return qualityOne(v, travNames, zero3Lo, x, sd, corr, full, func(s []spec, _ [][]float64) ([][]float64, float64, string) {
		t := float64(v)
		return [][]float64{{t / s[0].x, 2 * t / s[1].x, -t / s[2].x}}, 0, "length"
	})
}

// PipeTravelTimeU is PipeTravelTime with a Measured for each input.
func PipeTravelTimeU[T Float](length, diameter, flow Measured[T]) (Uncertain[T], error) {
	x, sd := fromMeasured(length, diameter, flow)
	p, err := travelTimeCore(x, sd, nil, false)
	return p.Uncertain(), err
}

// PipeTravelTimePropagate gives the full gradient; corr nil means identity.
func PipeTravelTimePropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := lawInputs(3, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	return travelTimeCore(x, stdDev, corr, true)
}

func outletLagCore[T Float](x, sd []T, corr [][]T, full bool) (Propagated[T], error) {
	v, err := PipeStepOutletLag(x[0], x[1], x[2], x[3], x[4])
	if err != nil {
		return Propagated[T]{}, err
	}
	return qualityOne(v, lagNames, lagLo, x, sd, corr, full, func(s []spec, r [][]float64) ([][]float64, float64, string) {
		co, cn, k, tt, t := s[0].x, s[1].x, s[2].x, s[3].x, s[4].x
		ex := func(a float64) float64 { return math.Exp(-(k * a)) }
		left := []float64{ex(t), 0, -(t * co * ex(t)), 0, -(k * co * ex(t))}
		right := []float64{0, ex(tt), -(tt * cn * ex(tt)), -(k * cn * ex(tt)), 0}
		// The quantity that decides the branch is d = time - travel_time.
		u3, u4 := s[3].u, s[4].u
		sdD := math.Sqrt(math.Max(u3*u3+u4*u4-2*u3*u4*r[3][4], 0))
		near := sdD > 0 && math.Abs(t-tt) <= 2*sdD
		here, other := right, left
		if t < tt {
			here, other = left, right
		}
		if near {
			return [][]float64{here, other}, math.Abs(cn-co) * ex(tt), "time"
		}
		return [][]float64{here}, 0, "time"
	})
}

// PipeStepOutletLagU is PipeStepOutletLag with a Measured for each input.
func PipeStepOutletLagU[T Float](cOld, cNew, k, travelTime, time Measured[T]) (Uncertain[T], error) {
	x, sd := fromMeasured(cOld, cNew, k, travelTime, time)
	p, err := outletLagCore(x, sd, nil, false)
	return p.Uncertain(), err
}

// PipeStepOutletLagPropagate gives the full gradient; corr nil means identity.
func PipeStepOutletLagPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := lawInputs(5, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	return outletLagCore(x, stdDev, corr, true)
}

// cmixGradient is the gradient of c_in + (conc - c_in) exp(-B w(x)) in the order
// of TankCmixStep, with B = inflow dt / V, x = (inflow - outflow) dt / V and
// w(x) = ln(1 + x) / x; it is analytic across inflow = outflow.
func cmixGradient(p [6]float64) []float64 {
	v, conc, cIn, inflow, outflow, dt := p[0], p[1], p[2], p[3], p[4], p[5]
	net := inflow - outflow
	xx := net * dt / v
	var w, dw float64
	if math.Abs(xx) < 1e-4 {
		w = 1 - xx/2 + xx*xx/3 - xx*xx*xx/4
		dw = -0.5 + 2*xx/3 - 0.75*xx*xx
	} else {
		w = math.Log1p(xx) / xx
		dw = (xx/(1+xx) - math.Log1p(xx)) / (xx * xx)
	}
	b := inflow * dt / v
	ratio := math.Exp(-(b * w))
	dRatio := func(db, dx float64) float64 { return -(ratio * (w*db + b*dw*dx)) }
	diff := conc - cIn
	return []float64{
		diff * dRatio(-b/v, -xx/v), ratio, 1 - ratio,
		diff * dRatio(dt/v, dt/v), diff * dRatio(0, -dt/v), diff * dRatio(inflow/v, net/v),
	}
}

func tankCmixCore[T Float](x, sd []T, corr [][]T, full bool) (Propagated[T], error) {
	v, err := TankCmixStep(x[0], x[1], x[2], x[3], x[4], x[5])
	if err != nil {
		return Propagated[T]{}, err
	}
	var near bool
	out, err := qualityOne(v, cmixNames, cmixLo, x, sd, corr, full, func(s []spec, r [][]float64) ([][]float64, float64, string) {
		var p [6]float64
		for i := range p {
			p[i] = s[i].x
		}
		// The code changes its branch at inflow = outflow; the value has no step there.
		u3, u4 := s[3].u, s[4].u
		sdN := math.Sqrt(math.Max(u3*u3+u4*u4-2*u3*u4*r[3][4], 0))
		near = sdN > 0 && math.Abs(p[3]-p[4]) <= 2*sdN
		return [][]float64{cmixGradient(p)}, 0, "inflow"
	})
	if err != nil {
		return out, err
	}
	if near && out.Err == nil && out.Warning == nil {
		out.Warning = nearLimit("inflow")
	}
	return out, nil
}

// TankCmixStepU is TankCmixStep with a Measured for each input.
func TankCmixStepU[T Float](volume, conc, cIn, inflow, outflow, dt Measured[T]) (Uncertain[T], error) {
	x, sd := fromMeasured(volume, conc, cIn, inflow, outflow, dt)
	p, err := tankCmixCore(x, sd, nil, false)
	return p.Uncertain(), err
}

// TankCmixStepPropagate gives the full gradient; corr nil means identity.
func TankCmixStepPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := lawInputs(6, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	return tankCmixCore(x, stdDev, corr, true)
}

func pumpCurveCore[T Float](x, sd []T, corr [][]T, full bool) ([3]Propagated[T], error) {
	plain, err := PumpCurveOnePoint(x[0], x[1])
	if err != nil {
		return [3]Propagated[T]{}, err
	}
	s, err := makeSpecs(pumpNames, x, sd, pumpLo)
	if err != nil {
		return [3]Propagated[T]{}, err
	}
	r, err := makeCorr(corr, 2)
	if err != nil {
		return [3]Propagated[T]{}, err
	}
	q, h, c := s[0].x, s[1].x, float64(plain[1])
	grads := [3][]float64{{0, 4.0 / 3.0}, {-2 * c / q, c / h}, {0, 0}}
	var out [3]Propagated[T]
	for k := range out {
		out[k] = combine(plain[k], s, r, [][]float64{grads[k]}, 0, "flow", full)
	}
	return out, nil
}

// PumpCurveOnePointU is PumpCurveOnePoint with a Measured for each input;
// the exponent is a constant, so its standard deviation is 0.
func PumpCurveOnePointU[T Float](flow, head Measured[T]) ([3]Uncertain[T], error) {
	x, sd := fromMeasured(flow, head)
	p, err := pumpCurveCore(x, sd, nil, false)
	return [3]Uncertain[T]{p[0].Uncertain(), p[1].Uncertain(), p[2].Uncertain()}, err
}

// PumpCurveOnePointPropagate gives the full gradients; corr nil means identity.
func PumpCurveOnePointPropagate[T Float](x, stdDev []T, corr [][]T) ([3]Propagated[T], error) {
	if err := lawInputs(2, x, stdDev); err != nil {
		return [3]Propagated[T]{}, err
	}
	return pumpCurveCore(x, stdDev, corr, true)
}

// DarcyWeisbachLossCwU is DarcyWeisbachLossCw with a Measured for each input.
func DarcyWeisbachLossCwU[T Float](q, length, diameter, roughness, viscosity Measured[T]) ([2]Uncertain[T], error) {
	x, sd := fromMeasured(q, length, diameter, roughness, viscosity)
	plain, err := DarcyWeisbachLossCw(x[0], x[1], x[2], x[3], x[4])
	if err != nil {
		return [2]Uncertain[T]{}, err
	}
	return uncertainPair(lossCore(plain, x, sd, nil, true, false))
}

// DarcyWeisbachLossCwPropagate gives the full gradients; corr nil means identity.
func DarcyWeisbachLossCwPropagate[T Float](x, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	if err := lawInputs(5, x, stdDev); err != nil {
		return [2]Propagated[T]{}, err
	}
	plain, err := DarcyWeisbachLossCw(x[0], x[1], x[2], x[3], x[4])
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	return lossCore(plain, x, stdDev, corr, true, true)
}
