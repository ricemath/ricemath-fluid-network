package fluidnetwork

func checkTankLevel[T Float](tank *Tank[T], level T) error {
	if isFinite(level) && level >= tank.MinLevel && level <= tank.MaxLevel {
		return nil
	}
	return &InvalidInputError{"level", "must be finite and in [min_level, max_level]"}
}

func clampLevel[T Float](value, low, high T) T {
	if value < low {
		return low
	}
	if value > high {
		return high
	}
	return value
}

// TankArea returns pi*diameter^2/4 in m^2. tank must be non-nil.
// InvalidInputError names the first field rejected by Tank.Check;
// NoValueError reports a nonfinite area.
func TankArea[T Float](tank *Tank[T]) (T, error) {
	if err := tank.Check(); err != nil {
		return 0, err
	}
	return scalarValue(area(tank.Diameter))
}

// TankVolume returns area*level in m^3, level in m above the bottom.
// tank must be non-nil. InvalidInputError names a Tank.Check field then level
// (finite, within limits); NoValueError reports a nonfinite volume.
func TankVolume[T Float](tank *Tank[T], level T) (T, error) {
	if err := tank.Check(); err != nil {
		return 0, err
	}
	if err := checkTankLevel(tank, level); err != nil {
		return 0, err
	}
	return scalarValue(area(tank.Diameter) * level)
}

// TankStep returns clamp(level+inflow*dt/area,min,max) in m, with inflow
// in m^3/s and dt in s. tank must be non-nil. InvalidInputError names a tank
// field, level (within limits), inflow (finite), then dt (finite, >0).
// NoValueError reports a nonfinite result after clamping.
func TankStep[T Float](tank *Tank[T], level, inflow, dt T) (T, error) {
	if err := tank.Check(); err != nil {
		return 0, err
	}
	if err := checkTankLevel(tank, level); err != nil {
		return 0, err
	}
	if err := checkFinite("inflow", inflow); err != nil {
		return 0, err
	}
	if err := checkPositive("dt", dt); err != nil {
		return 0, err
	}
	newLevel := level + T(inflow*dt/area(tank.Diameter))
	return scalarValue(clampLevel(newLevel, tank.MinLevel, tank.MaxLevel))
}

// PatternFactor returns factors[floor(time/step) mod len], dimensionless,
// with step and time in s. InvalidInputError names factors (nonempty, finite,
// >=0), step (finite, >0), then time (finite, >=0). NoValueError means a
// nonfinite index or factor. Floating indices have the precision of T.
func PatternFactor[T Float](factors []T, step, time T) (T, error) {
	if len(factors) == 0 {
		return 0, &InvalidInputError{"factors", "must hold at least one value, each finite and not less than 0"}
	}
	for _, factor := range factors {
		if err := checkNonNegative("factors", factor); err != nil {
			return 0, err
		}
	}
	if err := checkPositive("step", step); err != nil {
		return 0, err
	}
	if err := checkNonNegative("time", time); err != nil {
		return 0, err
	}
	i, n := floor(time/step), T(0)
	for range factors {
		n += 1
	}
	m := i - T(n*floor(i/n))
	left, chosen := m, T(0)
	for _, factor := range factors {
		if left >= 0 && left < 1 {
			chosen = factor
		}
		left -= 1
	}
	v, err := values([2]T{m, chosen})
	return v[1], err
}

func checkTankCurve[T Float](curve [][2]T) error {
	if len(curve) < 2 {
		return &InvalidInputError{"curve", "must contain at least two points"}
	}
	for i, p := range curve {
		if err := checkNonNegative("curve", p[0]); err != nil {
			return err
		}
		if err := checkNonNegative("curve", p[1]); err != nil {
			return err
		}
		if i > 0 && (p[0] <= curve[i-1][0] || p[1] <= curve[i-1][1]) {
			return &InvalidInputError{"curve", "coordinates must strictly increase"}
		}
	}
	return nil
}

func tankCurveValue[T Float](curve [][2]T, x T, name string) (T, error) {
	if err := checkTankCurve(curve); err != nil {
		return 0, err
	}
	if err := checkFinite(name, x); err != nil {
		return 0, err
	}
	axis := 0
	if name != "level" {
		axis = 1
	}
	for i, p := range curve {
		nextX, nextY := p[axis], p[1-axis]
		if x < nextX {
			if i == 0 {
				return 0, &InvalidInputError{name, "must be within the curve"}
			}
			leftX, leftY := curve[i-1][axis], curve[i-1][1-axis]
			return scalarValue(leftY + T((x-leftX)*((nextY-leftY)/(nextX-leftX))))
		}
	}
	last := curve[len(curve)-1]
	if x <= last[axis] {
		return scalarValue(last[1-axis])
	}
	return 0, &InvalidInputError{name, "must be within the curve"}
}

// CurveTankVolume interpolates v=v0+(level-h0)*(v1-v0)/(h1-h0), in m^3.
// InvalidInputError names curve (>=2 finite, nonnegative, strictly increasing
// level/volume points), then level (finite m, within curve).
// NoValueError reports a nonfinite interpolated result.
func CurveTankVolume[T Float](curve [][2]T, level T) (T, error) {
	return tankCurveValue(curve, level, "level")
}

// CurveTankLevel interpolates h=h0+(volume-v0)*(h1-h0)/(v1-v0), in m.
// InvalidInputError names curve (>=2 finite, nonnegative, strictly increasing
// level/volume points), then volume (finite m^3, within curve).
// NoValueError reports a nonfinite interpolated result.
func CurveTankLevel[T Float](curve [][2]T, volume T) (T, error) {
	return tankCurveValue(curve, volume, "volume")
}

// TankFillTime returns abs(end-level)*area/abs(inflow) in s, choosing the
// upper limit for positive inflow (m^3/s), otherwise the lower limit.
// tank must be non-nil. InvalidInputError names a tank field, level, then
// nonfinite inflow. NoValueError reports zero inflow or a nonfinite result.
func TankFillTime[T Float](tank *Tank[T], level, inflow T) (T, error) {
	if err := tank.Check(); err != nil {
		return 0, err
	}
	if err := checkTankLevel(tank, level); err != nil {
		return 0, err
	}
	if err := checkFinite("inflow", inflow); err != nil {
		return 0, err
	}
	end := tank.MinLevel
	if inflow > 0 {
		end = tank.MaxLevel
	}
	return scalarValue(abs(end-level) * area(tank.Diameter) / abs(inflow))
}

// CurveTankFillTime returns abs(endVolume-volume(level))/abs(inflow) in s,
// choosing the last endpoint for positive inflow (m^3/s), otherwise the first.
// InvalidInputError names curve, level, then nonfinite inflow.
// NoValueError reports nonfinite interpolation, zero inflow or nonfinite time.
func CurveTankFillTime[T Float](curve [][2]T, level, inflow T) (T, error) {
	volume, err := CurveTankVolume(curve, level)
	if err != nil {
		return 0, err
	}
	if err := checkFinite("inflow", inflow); err != nil {
		return 0, err
	}
	end := curve[0][1]
	if inflow > 0 {
		end = curve[len(curve)-1][1]
	}
	return scalarValue(abs(end-volume) / abs(inflow))
}

// CurveTankStep returns level(clamp(volume(level)+inflow*dt,v0,vLast)) in m,
// with inflow in m^3/s and dt in s. InvalidInputError names curve, level,
// inflow (finite), then dt (finite, >0); interpolation may also reject volume.
// NoValueError reports a nonfinite interpolated result.
func CurveTankStep[T Float](curve [][2]T, level, inflow, dt T) (T, error) {
	volume, err := CurveTankVolume(curve, level)
	if err != nil {
		return 0, err
	}
	if err := checkFinite("inflow", inflow); err != nil {
		return 0, err
	}
	if err := checkPositive("dt", dt); err != nil {
		return 0, err
	}
	newVolume := clampLevel(volume+T(inflow*dt), curve[0][1], curve[len(curve)-1][1])
	return CurveTankLevel(curve, newVolume)
}
