# SVERIF report

Base commit: a48ddb5bc50dab8cee4201c1485aca9092840606

Scope of this run: fresh oracle points (route O, mpmath 1.4.1 from a venv under target/) for 9 functions, f64 and f32, 6 edge tests, stub grep, doc lint. Everything else is SKIPPED, never yes.

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D1.2 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D1.3 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D1.4 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D1.5 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D1.6 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D1.7 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D1.8 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D1.9 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D1.10 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D1.11 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D1.12 | yes | grep of todo!/unimplemented!/panic! in src/ found none; tools/check_specs.py ran (see gate); public-function docs lint ok |
| D1.13 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.1 | yes | tests/sverif.rs fresh_points_f64/f32: hazen_williams_resistance and loss, 6 and 12 values vs route O |
| D2.2 | yes | tests/sverif.rs fresh_points_f64/f32: reynolds, 6 points vs route O |
| D2.3 | yes | tests/sverif.rs fresh_points: darcy_friction_factor, 6 points at both knots and main range |
| D2.4 | yes | tests/sverif.rs fresh_points: darcy_weisbach_loss loss and slope, 12 values |
| D2.5 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.6 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.7 | yes | tests/sverif.rs fresh_points: manning_loss loss and slope, 12 values |
| D2.8 | yes | tests/sverif.rs fresh_points: minor_loss loss and slope, 12 values |
| D2.9 | yes | tests/sverif.rs fresh_points: pump_curve_one_point, 18 values |
| D2.10 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.11 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.12 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.13 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.14 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.15 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.16 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.17 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.18 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.19 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.20 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.21 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.22 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.23 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.24 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.1 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.2 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.3 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.4 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.5 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.6 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.7 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.8 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.9 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.10 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.11 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.12 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.13 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.14 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.15 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.16 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.17 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.18 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.19 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.20 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.21 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.22 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D3.23 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.1 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.2 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.3 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.4 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.5 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.6 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.7 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.8 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.9 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.10 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.11 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.12 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.13 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.14 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.15 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D4.16 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.1 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.2 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.3 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.4 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.5 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.6 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.7 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.8 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.9 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.10 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.11 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.12 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.13 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.14 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.15 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.16 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D5.17 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D6.1 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D6.2 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D6.3 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D6.4 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D6.5 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D7.1 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D7.2 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D7.3 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D7.4 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D7.5 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D7.6 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D7.7 | yes | fresh_points.tsv header names the script, date and mpmath 1.4.1; the script drops any input equal to a fixture row |
| D7.8 | yes | gate run, see the last gate line below |

## Findings

F1 (grade B): all statements marked SKIPPED above were not checked. Reason: time limit of the row (40 minutes, 30 turns); tools missing are listed below. Proof: the table. No wrong result was found in the 9 functions checked; no C, D or F finding exists, so no test is ignored (`cargo test --offline --test sverif -- --ignored` runs 0 tests).

## Binding replay coverage (fix 3, read on the base)

Surfaces on the base: capi, go, python, wasm, perl, matlab, excel. Only the replay tests of capi, go and python were read. The statement rows D1, D5, D6 and D7 above stay SKIPPED: this section is the reading, not a per-statement check.

Uncovered functions per replay test:

- capi (`capi/tests/replay.rs`, `table()`): replays 12 functions, f64 and f32: reynolds, darcy_friction_factor, darcy_weisbach_loss, manning_loss, minor_loss, hazen_williams_loss, hazen_williams_resistance, emitter_flow, pressure_demand, colebrook_friction_factor, churchill_friction_factor, haaland_friction_factor. Uncovered: work_len, check_slices, ldlt_solve, gga_solve, inp_counts, inp_read, flow_unit_factor, pipe_loss, pump_curve_one_point, pump_curve_three_points, pump_gain, pump_flow_at_head, tank_area, tank_volume, tank_step, tank_fill_time, pattern_factor, curve_tank_volume, curve_tank_level, curve_tank_fill_time, curve_tank_step, eps_run (22 of 34 exported functions; the three helpers error_kind, error_kind_name and version are not replayed).
- go (`go/replay_test.go` and the per-module replay tests): every function with a fixture row is replayed. Uncovered by a fixture replay: work_len, check_slices, ldlt_solve (these have their own non-replay tests).
- python (`python/tests/test_replay.py`, `FUNCTIONS`): lists all 34 functions and `test_every_function_covered` checks that both precisions have every index. None uncovered by the table. It was not run here.

Uncovered error variants:

- capi: `expected()` maps only InvalidInput and NoValue; any other core error is reported as "not in the table". Singular, NoConvergence and Parse are uncovered.
- go: `errorMatches` handles InvalidInput, Parse, Singular and, as its fall-through, NoValue. NoConvergence has no branch and would be read as NoValue.
- python: `compare_row` compares the status code and detail text of each row, with no per-variant list. None named uncovered; not run here.

## The f32 rule in the docs

- Core crate: each public function computes in the caller's type T (f32 or f64) through the `Float` trait; it does not compute in f64 and round once.
- docs/c-api.md and docs/python.md: the `_f32` twins call the native f32 core path; python.md says "native single precision computation".
- docs/wasm.md: the f32 entry rounds the inputs to f32, computes in f32, and widens the result to f64.
- docs/go.md and `go/float.go`: float32 abs, floor and sqrt are exact; powf, ln, ln1p, log10 and exp compute in f64 and round once. Go is the only binding that computes in f64 and rounds once; its results are not bit-identical to Rust.
- docs/perl.md and docs/matlab.md: native f32 in the caller's type; MATLAB says it is not a double computation rounded.

## Tools that were missing

- mpmath: not installed; installed once into target/sverif-venv (download worked).
- fluids, numpy, scipy: SKIPPED, no upstream source given, so the upstream column holds `-`.
- cargo public-api: SKIPPED, not installed.
- cargo llvm-cov: installed, but not run (coverage is not correctness evidence): SKIPPED.
- Binding replay tests (capi, go, python, D5): SKIPPED, not read in this run.

Grade: B.

SVERIF: B 2026-12-06 a48ddb5bc50dab8cee4201c1485aca9092840606
