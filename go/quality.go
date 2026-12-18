package fluidnetwork

// BulkDecay returns c0*exp(-k*time) in mg/L; k in 1/s (>0 decay, <0 growth), time in s.
// InvalidInputError names c0 (finite, >=0), k (finite), time (finite, >=0); NoValueError reports nonfinite results.
func BulkDecay[T Float](c0, k, time T) (T, error) {
	if err := firstError(checkNonNegative("c0", c0), checkFinite("k", k), checkNonNegative("time", time)); err != nil {
		return 0, err
	}
	return scalarValue(c0 * exp(-T(k*time)))
}

// WallRateFirstOrder returns 2*kw*kf/(radius*(kw+kf)) in 1/s; kw, kf in m/s, radius in m.
// InvalidInputError names kw (finite, >=0), kf (finite, >0), radius (finite, >0); NoValueError reports nonfinite results.
func WallRateFirstOrder[T Float](kw, kf, radius T) (T, error) {
	if err := firstError(checkNonNegative("kw", kw), checkPositive("kf", kf), checkPositive("radius", radius)); err != nil {
		return 0, err
	}
	return scalarValue(T(2*kw*kf) / (radius * (kw + kf)))
}

// NodeMix returns the flow-weighted mean concentration in mg/L of inflows (m^3/s) with concs (mg/L).
// InvalidInputError names flows (same nonzero length as concs, finite, >=0), concs (finite, >=0), total inflow (>0); NoValueError reports nonfinite results.
func NodeMix[T Float](flows, concs []T) (T, error) {
	if len(flows) != len(concs) || len(flows) == 0 {
		return 0, &InvalidInputError{"flows", "length differs from concs or is zero"}
	}
	total, mass := T(0), T(0)
	for i, q := range flows {
		if err := firstError(checkNonNegative("flow", q), checkNonNegative("conc", concs[i])); err != nil {
			return 0, err
		}
		total += q
		mass += T(q * concs[i])
	}
	if err := checkPositive("total inflow", total); err != nil {
		return 0, err
	}
	return scalarValue(mass / total)
}

// PipeTravelTime returns length*pi*diameter^2/4/flow in s; length, diameter in m, flow in m^3/s.
// InvalidInputError names length, diameter, flow (finite, >0); NoValueError reports nonfinite results.
func PipeTravelTime[T Float](length, diameter, flow T) (T, error) {
	if err := firstError(checkPositive("length", length), checkPositive("diameter", diameter), checkPositive("flow", flow)); err != nil {
		return 0, err
	}
	return scalarValue(length * area(diameter) / flow)
}

// PipeStepOutletLag returns the LAG outlet concentration in mg/L after a step change at the inlet: cOld reacted for time
// before travelTime (s), else cNew reacted for travelTime; rate k in 1/s.
// InvalidInputError names travelTime (>0), time (>=0), then BulkDecay arguments; NoValueError reports nonfinite results.
func PipeStepOutletLag[T Float](cOld, cNew, k, travelTime, time T) (T, error) {
	if err := firstError(checkPositive("travel_time", travelTime), checkNonNegative("time", time)); err != nil {
		return 0, err
	}
	if time < travelTime {
		return BulkDecay(cOld, k, time)
	}
	return BulkDecay(cNew, k, travelTime)
}

// TankCmixStep returns the complete-mix tank concentration in mg/L after dt s at constant flows (exact, no reaction).
// volume in m^3 (>0), flows in m^3/s (>=0), dt in s (>=0); the end volume volume+(inflow-outflow)*dt must be >0.
// InvalidInputError names the argument or end volume; NoValueError reports nonfinite results.
func TankCmixStep[T Float](volume, conc, cIn, inflow, outflow, dt T) (T, error) {
	if err := firstError(checkPositive("volume", volume), checkNonNegative("conc", conc), checkNonNegative("c_in", cIn),
		checkNonNegative("inflow", inflow), checkNonNegative("outflow", outflow), checkNonNegative("dt", dt)); err != nil {
		return 0, err
	}
	net := inflow - outflow
	end := volume + T(net*dt)
	if err := checkPositive("end volume", end); err != nil {
		return 0, err
	}
	var ratio T
	if net == 0 {
		ratio = exp(-T(inflow * dt / volume))
	} else {
		ratio = powf(volume/end, inflow/net)
	}
	return scalarValue(cIn + T((conc-cIn)*ratio))
}

// drawSegments returns the mean concentration of take m^3 drawn from segments in the given order.
func drawSegments[T Float](volumes, concs []T, newestFirst bool, take T) (T, error) {
	if len(volumes) != len(concs) {
		return 0, &InvalidInputError{"volumes", "length differs from concs"}
	}
	if err := checkPositive("outflow volume", take); err != nil {
		return 0, err
	}
	left, mass := take, T(0)
	for n := range volumes {
		i := n
		if newestFirst {
			i = len(volumes) - 1 - n
		}
		if err := firstError(checkNonNegative("segment volume", volumes[i]), checkNonNegative("segment conc", concs[i])); err != nil {
			return 0, err
		}
		part := volumes[i]
		if part >= left {
			part = left
		}
		mass += T(part * concs[i])
		left -= part
		if left <= 0 {
			return scalarValue(mass / take)
		}
	}
	return 0, &InvalidInputError{"outflow volume", "exceeds the tank volume"}
}

// TankFifoOutflow returns the FIFO outflow concentration in mg/L for outVolume m^3 (>0, at most the total).
// Segments volumes (m^3) and concs (mg/L) run from oldest to newest; the oldest water leaves first.
// InvalidInputError names volumes, concs, segment values or outflow volume; NoValueError reports nonfinite results.
func TankFifoOutflow[T Float](volumes, concs []T, outVolume T) (T, error) {
	return drawSegments(volumes, concs, false, outVolume)
}

// TankLifoOutflow is TankFifoOutflow but the newest water leaves first.
func TankLifoOutflow[T Float](volumes, concs []T, outVolume T) (T, error) {
	return drawSegments(volumes, concs, true, outVolume)
}
