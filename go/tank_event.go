package fluidnetwork

// eventTime returns the time from a volume gap and a net inflow; ok is false when no event is ahead.
func eventTime[T Float](gap, inflow T) (t T, ok bool, err error) {
	if finiteErr := checkFinite("inflow", inflow); finiteErr != nil {
		return 0, false, finiteErr
	}
	if inflow == 0 || T(gap*inflow) < 0 {
		return 0, false, nil
	}
	t, err = scalarValue(gap / inflow)
	return t, err == nil, err
}

// TankEventTimeLin returns the time in s to reach target level (m) in a cylindrical tank at constant net inflow (m^3/s), method LIN.
// ok is false for zero inflow or a flow away from the target; a target equal to level gives 0, true.
// InvalidInputError names a tank field, level or target (within limits), or inflow (finite); NoValueError reports nonfinite results.
func TankEventTimeLin[T Float](tank *Tank[T], level, target, inflow T) (t T, ok bool, err error) {
	now, err := TankVolume(tank, level)
	if err != nil {
		return 0, false, err
	}
	end, err := TankVolume(tank, target)
	if err != nil {
		return 0, false, err
	}
	return eventTime(end-now, inflow)
}

// CurveTankEventTimeLin is TankEventTimeLin for a tank with a (level m, volume m^3) curve.
// InvalidInputError names curve, level, target (within the curve) or inflow (finite); NoValueError reports nonfinite results.
func CurveTankEventTimeLin[T Float](curve [][2]T, level, target, inflow T) (t T, ok bool, err error) {
	now, err := CurveTankVolume(curve, level)
	if err != nil {
		return 0, false, err
	}
	end, err := CurveTankVolume(curve, target)
	if err != nil {
		return 0, false, err
	}
	return eventTime(end-now, inflow)
}

// EventStep returns dt in s cut to the event time when the event comes first; ok false (no event) leaves dt.
// InvalidInputError names dt (finite, >0).
func EventStep[T Float](dt, event T, ok bool) (T, error) {
	if err := checkPositive("dt", dt); err != nil {
		return 0, err
	}
	if ok {
		if err := checkNonNegative("event", event); err != nil {
			return 0, err
		}
		if event < dt {
			return event, nil
		}
	}
	return dt, nil
}
