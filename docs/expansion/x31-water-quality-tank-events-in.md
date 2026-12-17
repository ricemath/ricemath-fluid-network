# X31, part 1 of 3: variable-area tanks in the solve

Search of `src/`: `src/tank.rs` had the volume curve conversions and the explicit Euler step of one curve tank,
but `eps_run` took only cylindrical tanks. No licence forbids curve tanks; the owner asked for them on 2026-12-15.

## Variable-area tanks

A curve is a slice of `(level m, volume m^3)` points, piecewise linear, strictly increasing in both.

- **level to volume**: already present, `src/tank.rs`,
  `curve_tank_volume<T: Float>(curve: &[[T; 2]], level: T) -> Result<T, Error>`.
- **volume to level**: already present, `src/tank.rs`,
  `curve_tank_level<T: Float>(curve: &[[T; 2]], volume: T) -> Result<T, Error>`.
- **time to a curve end**: already present, `src/tank.rs`,
  `curve_tank_fill_time<T: Float>(curve: &[[T; 2]], level: T, inflow: T) -> Result<T, Error>`.
- **explicit Euler step**: already present, `src/tank.rs`,
  `curve_tank_step<T: Float>(curve: &[[T; 2]], level: T, inflow: T, dt: T) -> Result<T, Error>`.
- **run with curve tanks, explicit Euler**: built, `src/eps_curve.rs`,
  `eps_run_curve_euler<T: Float>(model: &EpsModel<'_, T>, curves: &[&[[T; 2]]], options: &Options<T>, buffers: EpsBuffers<'_, T>, results: EpsResults<'_, T>) -> Result<(), Error>`.
- **run with curve tanks, trapezoidal (Heun)**: built, `src/eps_curve.rs`,
  `eps_run_curve_trap<T: Float>(model: &EpsModel<'_, T>, curves: &[&[[T; 2]]], options: &Options<T>, buffers: EpsBuffers<'_, T>, results: EpsResults<'_, T>) -> Result<(), Error>`.
- **curve field in `Tank` or `EpsModel`**: left out, because a new field breaks callers.
- **other language ports, spec files**: left out; the task is for the Rust crate only.

## Sources

EPANET 2 Users Manual (Rossman 2000), written from memory; the trapezoidal (Heun) rule. No source text was read,
and no code of another solver. Reference levels: `tools/oracle/gen_eps_curve.py` (mpmath, 60 digits).
