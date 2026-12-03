# Changelog

## Unreleased

- Python ctypes package in `python/`, with thread and equal-bit tests and [docs/python.md](docs/python.md) with a checked example; not published.
- WebAssembly module and JavaScript wrapper in `wasm/`, with [docs/wasm.md](docs/wasm.md) and a gated Node example; not published.
- C library `capi/`: 71 exported functions with a generated header, error codes and details, tests and
  [docs/c-api.md](docs/c-api.md). Not published.

## 0.1.0 (not yet published)

- Head loss: `hazen_williams_resistance`, `hazen_williams_loss`, `reynolds`,
  `darcy_friction_factor`, `darcy_weisbach_loss`, `manning_loss`, `minor_loss`, `pipe_loss`.
- Pump curves and gain: `pump_curve_one_point`, `pump_curve_three_points`, `pump_gain`.
- Demand: `emitter_flow`, `pressure_demand`.
- Tanks and patterns: `tank_area`, `tank_volume`, `tank_step`, `pattern_factor`.
- Network solves: `gga_solve`, `eps_run`; input: `inp_counts`, `inp_read`, `flow_unit_factor`.
- Root re-exports of the function APIs and their types; shared `Float`, `Error`, model checks,
  caller work sizing and dense LDL^T solver. `f32`, `f64`, `no_std`, no allocation; only `libm`.
- [Validation report](docs/validation-report.json): route O fixture replay errors for all 22
  functions in both types, error-row counts and available route X counts. Independent route S
  checks the oracle; Rust tests check route P properties. Eight generated input files.
- README function and accuracy tables, network example and owner release checklist.
- Pure mechanics: no design rule and no content of any standard. Publication remains disabled.
