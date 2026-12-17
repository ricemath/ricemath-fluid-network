# X31, part 1 of 3: variable-area tanks in the solve

`src/tank.rs` had the curve conversions, but `eps_run` took only cylindrical tanks. No licence forbids curve tanks.

## Variable-area tanks

A curve is a slice of `(level m, volume m^3)` points, piecewise linear, strictly increasing in both.

- **level to volume**: already present, `curve_tank_volume<T: Float>(curve: &[[T; 2]], level: T) -> Result<T, Error>`.
- **volume to level**: already present, `curve_tank_level<T: Float>(curve: &[[T; 2]], volume: T) -> Result<T, Error>`.
- **time to a curve end**: already present,
  `curve_tank_fill_time<T: Float>(curve: &[[T; 2]], level: T, inflow: T) -> Result<T, Error>`.
- **explicit Euler step**: already present,
  `curve_tank_step<T: Float>(curve: &[[T; 2]], level: T, inflow: T, dt: T) -> Result<T, Error>`.
- **run with curve tanks, explicit Euler**: built, `src/eps_curve.rs`,
  `eps_run_curve_euler<T: Float>(model: &EpsModel<'_, T>, curves: &[&[[T; 2]]], options: &Options<T>, buffers: EpsBuffers<'_, T>, results: EpsResults<'_, T>) -> Result<(), Error>`.
- **run with curve tanks, trapezoidal (Heun)**: built, `src/eps_curve.rs`,
  `eps_run_curve_trap<T: Float>(model: &EpsModel<'_, T>, curves: &[&[[T; 2]]], options: &Options<T>, buffers: EpsBuffers<'_, T>, results: EpsResults<'_, T>) -> Result<(), Error>`.
- **curve field in `Tank` or `EpsModel`**: left out, because a new field breaks callers.
- **other language ports, spec files**: left out; the task is for the Rust crate only.

Sources: EPANET 2 Users Manual (Rossman 2000), from memory; the trapezoidal (Heun) rule. No source text or
solver code was read. Reference levels: `tools/oracle/gen_eps_curve.py` (mpmath).

# X31, part 2 of 3: tank events inside a step

`src/tank.rs` has the event-time functions and the step shortener. No licence or recorded decision forbids them.
Levels in m, flows in m^3/s, times in s. `Ok(None)` means no event: zero net inflow, or a flow away from the target.

## Tank events

- **time to a level, cylindrical tank, linear (lin)**: built, `src/tank.rs`,
  `tank_event_time_lin<T: Float>(tank: &Tank<T>, level: T, target: T, inflow: T) -> Result<Option<T>, Error>`.
- **time to a level, curve tank, frozen area (lin)**: built, `src/tank.rs`,
  `curve_event_time_lin<T: Float>(curve: &[[T; 2]], level: T, target: T, inflow: T) -> Result<Option<T>, Error>`.
- **time to a level, curve tank, integrated volume (vol)**: built, `src/tank.rs`,
  `curve_event_time_vol<T: Float>(curve: &[[T; 2]], level: T, target: T, inflow: T) -> Result<Option<T>, Error>`.
- **step shortened to the first event (vol)**: built, `src/tank.rs`,
  `tank_event_step_vol<T: Float>(tank: &Tank<T>, curve: &[[T; 2]], level: T, controls: &[T], inflow: T, dt: T) -> Result<(T, T), Error>`.
  It returns the used step and the new level; the event level is exact when the event ends the step.
- **time to full or empty, whole tank**: already present, `tank_fill_time` and `curve_tank_fill_time`.
- **root finding on the integrated level**: left out, because the volume curve is piecewise linear and `vol` is exact.

Sources: constant-inflow tank balance, from memory; no source text and no solver code was read.
Reference values: `tools/oracle/gen_tank_time.py` (mpmath). Tests: `tests/tank_time.rs`.
