package fluidnetwork

// EpsRunCurveEuler is EpsRun with variable-area tanks and the explicit Euler level step.
// curves holds one (level m, volume m^3) slice per tank, in tank order; an empty slice means the cylindrical tank.
// A curve has >=2 finite, nonnegative, strictly increasing points and covers [MinLevel, MaxLevel].
// InvalidInputError names curves (checked first) or any EpsRun field; other errors are those of EpsRun.
func EpsRunCurveEuler[T Float](model *EpsModel[T], curves [][][2]T, options *Options[T], buffers EpsBuffers[T], results EpsResults[T]) error {
	if err := checkEpsCurves(model.Tanks, curves); err != nil {
		return err
	}
	return epsRunCore(model, curves, options, buffers, results, false)
}

// EpsRunCurveTrap is EpsRunCurveEuler with the trapezoidal (Heun) level step: it solves at the start levels,
// predicts end levels by Euler, solves again, and moves each tank by the mean of the two inflows.
// Results hold the heads and flows of the first solve. buffers.Work needs WorkLen(nj,np)+nj+np values.
// Errors are those of EpsRunCurveEuler.
func EpsRunCurveTrap[T Float](model *EpsModel[T], curves [][][2]T, options *Options[T], buffers EpsBuffers[T], results EpsResults[T]) error {
	if err := checkEpsCurves(model.Tanks, curves); err != nil {
		return err
	}
	return epsRunCore(model, curves, options, buffers, results, true)
}
