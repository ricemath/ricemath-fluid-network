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

# X31, part 3 of 3: water quality

No water quality code was in `src/`, and no licence forbids it. Module `src/quality.rs`. Units: mg/L, s, 1/s, m^3, m^3/s, m.
Source: the EPANET 2 Users Manual (Rossman 2000) mass balance; no solver code was read. Tests: `tests/quality.rs` (closed forms, one RK4 check).

## Water quality

- **first-order bulk reaction**: built, `bulk_decay<T: Float>(c0: T, k: T, time: T) -> Result<T, Error>`.
- **first-order wall rate with mass transfer**: built, `wall_rate_first_order<T: Float>(kw: T, kf: T, radius: T) -> Result<T, Error>`.
- **mixing at a node**: built, `node_mix<T: Float>(flows: &[T], concs: &[T]) -> Result<T, Error>`. Zero total inflow gives `Error::InvalidInput`.
- **pipe travel time**: built, `pipe_travel_time<T: Float>(length: T, diameter: T, flow: T) -> Result<T, Error>`.
- **plug-flow transport, step change, LAG**: built, `pipe_step_outlet_lag<T: Float>(c_old: T, c_new: T, k: T, travel_time: T, time: T) -> Result<T, Error>`.
- **tank complete mix, CMIX (exact)**: built, `tank_cmix_step<T: Float>(volume: T, conc: T, c_in: T, inflow: T, outflow: T, dt: T) -> Result<T, Error>`.
- **tank FIFO outflow**: built, `tank_fifo_outflow<T: Float>(volumes: &[T], concs: &[T], out_volume: T) -> Result<T, Error>`.
- **tank LIFO outflow**: built, `tank_lifo_outflow<T: Float>(volumes: &[T], concs: &[T], out_volume: T) -> Result<T, Error>`.
- **segment-queue transport in a network, time-driven (LTD) and event-driven (ETD)**: left out; it needs a segment buffer design and a quality state in the solve. Continuation task.
- **two-compartment tank mixing (2COMP)**: left out, continuation task.
- **FIFO and LIFO segment updates after inflow**: left out, continuation task (only the outflow concentration is built).
- **reaction inside a tank step, limiting-concentration and nth-order kinetics**: left out; combine `bulk_decay` with the tank functions meanwhile.
- **Go port**: built in `go/` (`quality.go`, `tank_event.go`, `eps_curve.go`; `EpsRun` shares `epsRunCore`). Tests use closed forms and curve-equals-cylinder agreement with `EpsRun`.
- **independent mpmath fixtures, other language ports, spec files**: left out; `AGENTS.md` forbids a row to change `tools/` or `tests/fixtures/`. The tests use closed-form values.
- **Python port**: built in `python/` (ctypes; the pyo3 module holds only the error classes): the quality functions, `tank_event_time_lin`, `curve_tank_event_time_lin` and `event_step`, each with an `_f32` form. Event calls return `(time, has_event)` as the C export does. `eps_run_curve_euler` and `eps_run_curve_trap` have no C export, so they are left out. Tests: `python/tests/test_x31.py`.
- **Later work**: `eps_run_curve_euler` and `eps_run_curve_trap` are not yet in csharp, java and perl. R, Fortran, Excel XLL, Go, Ada, WebAssembly and the Excel add-in have them. MATLAB and COBOL cannot offer them: each needs C structures by value, and the MATLAB gateway and a COBOL `CALL` pass none.
