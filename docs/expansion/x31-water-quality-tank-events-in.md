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

No code in `src/` found the time inside a step at which a tank reaches a level, and no licence forbids it.

## Tank events

Method LIN: time = volume gap in the flow direction / net inflow. Works for cylindrical and curve tanks.

- **time to a level, cylindrical tank, LIN**: built, `src/tank_event.rs`,
  `tank_event_time_lin<T: Float>(tank: &Tank<T>, level: T, target: T, inflow: T) -> Result<Option<T>, Error>`.
- **time to a level, curve tank, LIN**: built, `src/tank_event.rs`,
  `curve_tank_event_time_lin<T: Float>(curve: &[[T; 2]], level: T, target: T, inflow: T) -> Result<Option<T>, Error>`.
- **shortened step**: built, `src/tank_event.rs`,
  `event_step<T: Float>(dt: T, event: Option<T>) -> Result<T, Error>`.
- **time to a tank end (full or empty)**: already present, `tank_fill_time` and `curve_tank_fill_time` in `src/tank.rs`.
- **root finding on the integrated level**: left out. For a cylinder and for a piecewise-linear volume curve the volume is linear in time at constant inflow, so it gives the same time as LIN.
- **event rows in the fixture generator, mpmath references, `spec/` file**: left out. `AGENTS.md` forbids a row to change `tools/` or `tests/fixtures/`; the tests use analytic test numbers. A separate fixture task is needed.
- **use inside `eps_run`**: left out; it needs changes to `src/eps.rs`, outside this row.

Source: the tank mass balance; no source text was read.
