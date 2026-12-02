package fluidnetwork

// PumpCurveOnePoint fits h = h0 - r*q^2 to flow (m^3/s), head (m):
// [h0,r,c] = [4*head/3, head/flow/flow/3, 2]. InvalidInputError names
// flow then head for nonfinite or nonpositive inputs; NoValueError means overflow.
func PumpCurveOnePoint[T Float](flow, head T) ([3]T, error) {
	if err := checkPositive("flow", flow); err != nil {
		return [3]T{}, err
	}
	if err := checkPositive("head", head); err != nil {
		return [3]T{}, err
	}
	return pumpValues([3]T{4 * head / 3, head / flow / flow / 3, 2})
}

func pumpValues[T Float](v [3]T) ([3]T, error) {
	for _, x := range v {
		if !isFinite(x) {
			return [3]T{}, &NoValueError{"a result is not a finite value of the type"}
		}
	}
	return v, nil
}

// PumpCurveThreePoints fits h = h0 - r*q^c with flow in m^3/s and head in m.
// c = log1p((h1-h2)/(h0-h1))/log1p((q2-q1)/q1), r = (h0-h1)/q1^c.
// InvalidInputError names points unless finite, q0=0, 0<q1<q2, h0>h1>h2>=0;
// NoValueError reports a nonfinite coefficient or exponent.
func PumpCurveThreePoints[T Float](points [3][2]T) ([3]T, error) {
	for _, p := range points {
		for _, v := range p {
			if err := checkFinite("points", v); err != nil {
				return [3]T{}, err
			}
		}
	}
	q0, h0 := points[0][0], points[0][1]
	q1, h1 := points[1][0], points[1][1]
	q2, h2 := points[2][0], points[2][1]
	if q0 != 0 || q1 <= 0 || q1 >= q2 || h0 <= h1 || h1 <= h2 || h2 < 0 {
		return [3]T{}, &InvalidInputError{"points", "must be (0, h0), (q1, h1), (q2, h2) with 0 < q1 < q2 and h0 > h1 > h2 >= 0"}
	}
	c := ln1p((h1-h2)/(h0-h1)) / ln1p((q2-q1)/q1)
	return pumpValues([3]T{h0, (h0 - h1) / powf(q1, c), c})
}

func checkPump[T Float](curve [3]T, speed T, inverse bool) error {
	if err := checkPositive("curve", curve[0]); err != nil {
		return err
	}
	var err error
	if inverse {
		err = checkPositive("curve", curve[1])
	} else {
		err = checkNonNegative("curve", curve[1])
	}
	if err != nil {
		return err
	}
	if err := checkPositive("curve", curve[2]); err != nil {
		return err
	}
	return checkPositive("speed", speed)
}

// PumpGain returns [h,dh/dq] for h = speed^2*h0 - r*speed^(2-c)*q^c,
// with h in m, q in m^3/s and dimensionless speed. InvalidInputError names
// curve (h0>0,r>=0,c>0), speed (>0), then q (>=0), all finite.
// NoValueError reports a nonfinite result, including q=0 with c<1.
func PumpGain[T Float](curve [3]T, speed, q T) ([2]T, error) {
	if err := checkPump(curve, speed, false); err != nil {
		return [2]T{}, err
	}
	if err := checkNonNegative("q", q); err != nil {
		return [2]T{}, err
	}
	h0, r, c := curve[0], curve[1], curve[2]
	s2, u, t := speed*speed, powf(speed, 2-c), powf(q, c-1)
	h := T(s2*h0) - T(r*u*(t*q))
	return values([2]T{h, -(c * r * u * t)})
}

// PumpFlowAtHead returns [q,dq/dh], q=(d/(r*speed^(2-c)))^(1/c),
// d=speed^2*h0-head, in m^3/s and (m^3/s)/m. InvalidInputError names
// curve (h0,r,c>0), speed (>0), then head (>=0), all finite.
// NoValueError reports head at/above shutoff or a nonfinite result.
func PumpFlowAtHead[T Float](curve [3]T, speed, head T) ([2]T, error) {
	if err := checkPump(curve, speed, true); err != nil {
		return [2]T{}, err
	}
	if err := checkNonNegative("head", head); err != nil {
		return [2]T{}, err
	}
	h0, r, c := curve[0], curve[1], curve[2]
	s2, u := speed*speed, powf(speed, 2-c)
	d := T(s2*h0) - head
	if d <= 0 {
		return [2]T{}, &NoValueError{"head is at or above pump shutoff"}
	}
	q := powf(d/(r*u), 1/c)
	return values([2]T{q, -(q / (c * d))})
}
