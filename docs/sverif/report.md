# SVERIF report

Base commit: a48ddb5bc50dab8cee4201c1485aca9092840606

Scope updated by FNET-SVERIF-FIX-1-FRESH-POINTS-REST: fresh oracle replay for 33 functions
in f64 and f32, using mpmath 1.3.0 from an available local package (no download).
There are 202 TSV rows (one complete call per row) and 502 scalar output values, including all ten fixed flow-unit codes.
Each other function has six fresh calls. Generated inputs are rounded to f32 first, so
both Rust types receive the same exact arguments. The generator excludes existing numeric
calls from tests/fixtures/ and tests/data/ after removing vector output indices.
Flow-unit codes enumerate a fixed API and are explicitly exempt from freshness.
The focused test file now has ten tests; the focused run passed in 0.09 seconds.
A yes below records the fresh numerical check described in its evidence; it does not
claim that every suggested route in dod.md was performed. Additional route limits follow the table.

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
| D2.5 | yes | tests/sverif.rs: Colebrook: six calls, factor by 60-digit implicit root and slope by mpmath.diff; fresh_points_f64/f32 |
| D2.6 | yes | tests/sverif.rs: Churchill and Haaland: six calls each against their own 60-digit defining expressions; fresh_points_f64/f32 |
| D2.7 | yes | tests/sverif.rs fresh_points: manning_loss loss and slope, 12 values |
| D2.8 | yes | tests/sverif.rs fresh_points: minor_loss loss and slope, 12 values |
| D2.9 | yes | tests/sverif.rs fresh_points: pump_curve_one_point, 18 values |
| D2.10 | yes | tests/sverif.rs: Three-point fit: six calls including three near-equal flow pairs; all coefficients replayed; generator also checks independent 100-digit fitted exponent (route S) |
| D2.11 | yes | tests/sverif.rs: Gain and slope: six curves/speeds with c below, equal to and above one; zero-flow finite-slope cases included; fresh_points_f64/f32 |
| D2.12 | yes | tests/sverif.rs: Inverse flow and slope: six fresh calls at heads below shutoff, including zero head and near-shutoff heads, against high-precision inverse power law |
| D2.13 | yes | tests/sverif.rs: pressure_demand: six fresh calls below, at and inside pressure branches; emitter_flow retains six fresh calls; both outputs replayed |
| D2.14 | yes | tests/sverif.rs: tank_area, tank_volume, tank_step: six calls each; area, volume, interior steps and both clamps checked against route O |
| D2.15 | yes | tests/sverif.rs: pattern_factor: six fresh factor/time calls including nonbinary step and long time; independent high-precision floor/modulo indexing |
| D2.16 | yes | tests/sverif.rs: curve_tank_volume and curve_tank_level: six fresh monotone curves each, including knots and final endpoints; independent high-precision linear interpolation |
| D2.17 | yes | tests/sverif.rs: tank_fill_time, curve_tank_fill_time and curve_tank_step: six calls each, signed inflows, directional limits, interior steps and both volume clamps |
| D2.18 | yes | tests/sverif.rs: pipe_loss: six signed-flow calls covering every Law with positive minor coefficients; both outputs compared with independent major-plus-minor oracle sums |
| D2.19 | yes | tests/sverif.rs: gga_solve: six fresh two-junction loop networks, all heads and flows replayed; generator checks 60-digit gradient results against 100-digit node-head roots |
| D2.20 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.21 | yes | tests/sverif.rs: eps_run: six fresh reservoir/tank/junction models, three hydraulic steps with changing demand factors; every head, flow, initial and final level replayed against independent oracle |
| D2.22 | yes | tests/sverif.rs: inp_counts and inp_read: six fresh ASCII texts encoded in TSV, all six supported sections; every count and numeric field, all IDs, options and open/closed statuses checked |
| D2.23 | yes | tests/sverif.rs: flow_unit_factor: all ten fixed unit variants checked against existing exact-definition oracle; fixed codes are not fresh numerical inputs |
| D2.24 | SKIPPED | tests/sverif.rs: Fresh work_len dimensions and six independent SPD solves pass in both types; ldlt_rejects_singular_and_small_relative_pivots verifies rejection. Integer-size overflow behavior remains SKIPPED in this row |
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
| D7.7 | yes | fresh_points.tsv header names script, UTC date, actual mpmath version and bounds; generator normalizes fixture vector indices and excludes numeric fixture/data calls; fixed unit codes are disclosed as repeats |
| D7.8 | SKIPPED | Current extension gate passed all checks before the XLL Wine harness, then Wine could not create its server directory under read-only /run/user/1000; no current GATE GREEN is claimed |

## Findings

F1 (grade B): all statements marked SKIPPED above were not checked. Reason: time limit of the row (40 minutes, 30 turns); tools missing are listed below. Proof: the table. No wrong result was found in the fresh numerical calls checked; no C, D or F finding exists, so no test is ignored (`cargo test --offline --test sverif -- --ignored` runs 0 tests).

## Tools that were missing

- mpmath: current run used an available local 1.3.0 package; no download or package source inspection.
- fluids, numpy, scipy: SKIPPED, no upstream source given, so the upstream column holds `-`.
- cargo public-api: SKIPPED, not installed.
- cargo llvm-cov: installed, but not run (coverage is not correctness evidence): SKIPPED.
- Binding replay tests (capi, go, python, D5): SKIPPED, not read in this run.

Grade: B.

SVERIF: B 2026-12-06 a48ddb5bc50dab8cee4201c1485aca9092840606

## Fresh-point extension evidence and limits

Given the generated TSV, when `cargo test --offline --test sverif` runs,
then `fresh_points_f64`, `fresh_points_f32` and
`remaining_functions_have_fresh_points` verify all listed calls and output counts.
`fresh_points_do_not_repeat_fixture_calls` checks the main numeric fixture calls again
in Rust. `shared_decoder_fixture_control` exercises the shared fixture decoder controls.
Nonfinite outputs and missing vector entries are rejected by the replay.

The scalar bound remains `256 * (eps * abs(o) + tiny)`. Newly added network calls use
`16384 * (eps * max(abs(output class)) + tiny)`, following the network scale and
existing fixture ceiling documented in PLAN.md. Heads, flows and levels have separate
scales; tiny loop flows therefore do not receive an inappropriate scalar relative bound.
No library code, existing fixture, oracle source under tools/oracle/, or gate was changed.

Route S was checked during generation for the three-point pump fit and loop networks.
Fresh upstream route X comparisons remain SKIPPED (no upstream package supplied).
Separate integration checks of tank area and an independent EPS root route remain
SKIPPED; the EPS oracle uses its own high-precision hydraulic solve and explicit steps.
D2.20 iteration internals and D2.24 integer-size overflow remain SKIPPED; this row
adds numerical observations rather than changing or certifying those contracts.

Current extension gate result: **environment-blocked at the XLL UDF harness under Wine**.
The gate passed fixture integrity, specs, documentation, formatting, all lint checks,
Rust workspace and no_std tests, microcontroller/Go cross-builds, Go race tests,
C checks (1177), WebAssembly replay (3196 rows), Perl (4353 tests), MATLAB
replay (2826 bound cases), Excel (20 tests), and the XLL cross-build and static analysis.
It exited 1 before running the XLL harness because Wine could not create
`/run/user/1000/wine/server-...` on the read-only runtime filesystem.
`XDG_RUNTIME_DIR` did not redirect Wine; a temporary namespace remap was also
blocked by the environment's namespace permissions. No gate check was skipped or weakened.
The remaining machine-dependent check is `XLL: UDF harness under wine`; therefore
no current `GATE GREEN` result is claimed. All requested test and generator code is written.

An earlier staticcheck cache failure was resolved by setting `XDG_CACHE_HOME`,
`GOCACHE`, `GOLANGCI_LINT_CACHE` and `STATICCHECK_CACHE` to writable directories
under `target/`. Focused verification: `cargo test --offline --locked -j 2 --test sverif`
passed all ten tests for both float types. Python lint and Rust clippy passed;
regeneration to a separate target file compared byte-identical with the committed TSV.
