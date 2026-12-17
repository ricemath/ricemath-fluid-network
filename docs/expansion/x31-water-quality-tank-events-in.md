# X31, part 1 of 3: variable-area tanks in the solve

Search of `src/` before this row: `src/tank.rs` had the volume curve conversions and the explicit Euler step of
one curve tank. `eps_run` took only cylindrical tanks, so a variable-area tank could not be in a network.
`PLAN.md` lists variable-area tanks as later work (a scope cut of release 0.1); the owner request of
2026-12-15 asks for them. No licence forbids it. Pure mechanics only; curves are caller inputs.

## Variable-area tanks

A curve is a slice of `(level m, volume m^3)` points, piecewise linear, strictly increasing in both.

- **level to volume**: already present, `src/tank.rs`,
  `curve_tank_volume<T: Float>(curve: &[[T; 2]], level: T) -> Result<T, Error>`.
- **volume to level**: already present, `src/tank.rs`,
  `curve_tank_level<T: Float>(curve: &[[T; 2]], volume: T) -> Result<T, Error>`.
- **time to a curve end**: already present, `src/tank.rs`,
  `curve_tank_fill_time<T: Float>(curve: &[[T; 2]], level: T, inflow: T) -> Result<T, Error>`.
- **explicit Euler step, old name**: already present, `src/tank.rs`,
  `curve_tank_step<T: Float>(curve: &[[T; 2]], level: T, inflow: T, dt: T) -> Result<T, Error>`.
  It keeps its name so that callers do not break.
- **explicit Euler step**: built, `src/eps_curve.rs`,
  `curve_tank_step_euler<T: Float>(curve: &[[T; 2]], level: T, inflow: T, dt: T) -> Result<T, Error>`.
- **trapezoidal step**: built, `src/eps_curve.rs`,
  `curve_tank_step_trap<T: Float>(curve: &[[T; 2]], level: T, inflow_start: T, inflow_end: T, dt: T) -> Result<T, Error>`.
- **run with curve tanks, explicit Euler**: built, `src/eps_curve.rs`,
  `eps_run_curve_euler<T: Float>(model: &EpsModel<'_, T>, curves: &[&[[T; 2]]], options: &Options<T>, buffers: EpsBuffers<'_, T>, results: EpsResults<'_, T>) -> Result<(), Error>`.
- **run with curve tanks, trapezoidal (Heun)**: built, `src/eps_curve.rs`,
  `eps_run_curve_trap<T: Float>(model: &EpsModel<'_, T>, curves: &[&[[T; 2]]], options: &Options<T>, buffers: EpsBuffers<'_, T>, results: EpsResults<'_, T>) -> Result<(), Error>`.
  `buffers.work` needs `work_len(nj, np) + nj + np` values.
- **curve field in `Tank` or `EpsModel`**: left out. Both types are built by field names, so a new field breaks
  callers. The curves are a separate argument; an empty curve means the cylindrical tank.
- **C library and other language ports**: left out. The task is for the Rust crate only.
- **spec files and fixtures in `tests/fixtures/`**: left out. `tools/check_specs.py` reads a fixed list of
  modules, which does not hold `eps_curve`. The reference levels are in `tests/data/eps_curve.tsv`, made by
  `tools/oracle/gen_eps_curve.py` (mpmath, 60 digits).

## Sources

Extended period simulation: EPANET 2 Users Manual (Rossman 2000), written from memory; trapezoidal (Heun) rule:
standard numerical method. No source text was read (offline run), and no code of another solver.
