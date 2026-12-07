# SVERIF report

<<<<<<< HEAD
Base commit: a48ddb5bc50dab8cee4201c1485aca9092840606

Scope: the original fresh oracle checks for 9 functions, plus the D3 edge matrices and D4 fresh-input properties in `tests/sverif.rs` for f64 and f32. The follow-up is tests only; production code and generated fixtures are unchanged. Remaining SKIPPED statements are not claims of success.
=======
Fresh calls for 31 functions replay in both types (`tests/sverif.rs`). Each has six
calls, rounded to f32 before evaluation. The generator rejects fixture/data duplicates.
Scalar bounds: `256*(eps*abs(o)+tiny)`; network bounds: `16384*(eps*class_max+tiny)`.
Evidence below describes numerical checks; other routes remain SKIPPED.
>>>>>>> origin/dev-001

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
<<<<<<< HEAD
| D2.1 | yes | tests/sverif.rs fresh_points_both_types: hazen_williams_resistance and loss, 6 and 12 values vs route O |
| D2.2 | yes | tests/sverif.rs fresh_points_both_types: reynolds, 6 points vs route O |
| D2.3 | yes | tests/sverif.rs fresh_points_both_types: darcy_friction_factor, 6 points at both knots and main range |
| D2.4 | yes | tests/sverif.rs fresh_points_both_types: darcy_weisbach_loss loss and slope, 12 values |
| D2.5 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.6 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.7 | yes | tests/sverif.rs fresh_points_both_types: manning_loss loss and slope, 12 values |
| D2.8 | yes | tests/sverif.rs fresh_points_both_types: minor_loss loss and slope, 12 values |
| D2.9 | yes | tests/sverif.rs fresh_points_both_types: pump_curve_one_point, 18 values |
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
| D3.1 | yes | tests/sverif.rs: every_nonfinite_argument_f64/f32 checks each scalar and nested float field; eps_properties_both_types covers EPS pattern and time steps. |
| D3.2 | yes | tests/sverif.rs: finite_edge_matrix_both_types: each argument alone at signed zero, -1, signed smallest subnormal and signed largest finite; domain errors distinguished from NoValue; successful outputs checked finite |
| D3.3 | yes | tests/sverif.rs: first_invalid_argument_across_the_matrix; tests/law.rs: invalid_inputs_and_check_order. |
| D3.4 | partial | tests/sverif.rs: representable_loss_survives_resistance_overflow: f32/f64 Hazen-Williams resistance/loss and minor loss; full per-function overflow oracle coverage remains unverified |
| D3.5 | yes | tests/sverif.rs: representable_loss_survives_resistance_overflow: independent velocity-form loss for a tiny pipe; finite_edge_matrix_both_types includes maximum length |
| D3.6 | partial | tests/darcy.rs: friction_continuous_at_knots and odd_loss_and_zero_laminar_slope; one-sided slope continuity is not rechecked in this follow-up. |
| D3.7 | partial | tests/sverif.rs: finite_edge_matrix_both_types checks roughness endpoints and rejected Re; exact Re=4000 boundary is covered by existing Colebrook replays. |
| D3.8 | yes | tests/sverif.rs: finite_edge_matrix_both_types; tests/friction_explicit.rs: replay_and_properties_f64/f32 checks the Haaland positive-t condition. |
| D3.9 | yes | tests/sverif.rs: finite_edge_matrix_both_types; fresh_loss_properties_both_types: zero K, positive-only parameters and coefficient scaling |
| D3.10 | partial | tests/pump.rs: close_flows_keep_the_exponent and three_point_input_errors_name_the_argument; tests/sverif.rs matrices check point ordering; no new near-equal-head oracle. |
| D3.11 | partial | tests/pump.rs: slope_at_zero_flow covers exponents below/above one; the exact exponent-one zero-flow branch is not separately checked here. |
| D3.12 | yes | tests/pump_inverse.rs: fixture_rows_f64/f32 checks shutoff errors; tests/sverif.rs matrices validate inverse parameters. |
| D3.13 | yes | tests/demand.rs: demand_is_continuous_at_both_limits and emitter_flow_and_slope_are_zero_at_and_below_zero; existing demand replays check endpoints. |
| D3.14 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks inward/outward and crossing steps at both limits. |
| D3.15 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks period repetition; tests/tank.rs replays cover pattern boundaries. |
| D3.16 | partial | tests/sverif.rs: both matrices check curve coordinates and query domains; exhaustive short/duplicate/decreasing curve-before-query ordering is not rechecked here. |
| D3.17 | yes | tests/sverif.rs: finite_edge_matrix_both_types covers zero inflow and fresh_storage_and_pump_properties_both_types checks zero-flow steps and endpoint events. |
| D3.18 | yes | tests/gga.rs: errors_and_slice_names checks the closed-pipe island and fixture_networks_conserve_flow_and_head checks fixed-to-fixed pipes. |
| D3.19 | partial | tests/gga.rs: errors_and_slice_names checks work/heads/flows; tests/eps.rs: wrong_slices_and_inputs_are_named checks EPS buffers; exhaustive topology validation remains unverified. |
| D3.20 | yes | tests/gga.rs: errors_and_slice_names checks NoConvergence { iterations: 1 } and callback error propagation. |
| D3.21 | yes | tests/sverif.rs: eps_properties_both_types checks full tank clamping with continuing flow and rejects invalid steps, step durations and patterns. |
| D3.22 | partial | tests/inp.rs: replay_f64/f32 exercises comments, tabs, mixed case and round-trip values; planted_error_lines checks fixture parse lines. No new parser case duplicates these tests. |
| D3.23 | yes | tests/sverif.rs matrices and representable_loss_survives_resistance_overflow cover InvalidInput/NoValue; tests/gga.rs: errors_and_slice_names covers Singular/NoConvergence/Parse propagation; tests/inp.rs: planted_error_lines reaches parser errors. |
| D4.1 | yes | tests/sverif.rs: fresh_loss_properties_both_types: signed sweep for all four loss laws; bitwise oddness and numerically equal slopes |
| D4.2 | yes | tests/sverif.rs: fresh_loss_properties_both_types: length scaling, resistance form, n*h/q slope, diameter and C monotonicity |
| D4.3 | yes | tests/darcy.rs: laminar_loss_linear_in_flow and turbulent_friction_monotonic use independent caller inputs. |
| D4.4 | yes | tests/colebrook.rs: close_to_swamee_jain_and_falling and slope_matches_central_difference exercise fresh f64 inputs; tests/sverif.rs: fresh_f32_derivative_and_composition checks fresh f32 derivatives. |
| D4.5 | yes | tests/friction_explicit.rs: replay_and_properties_f64/f32 checks fresh low-Re Churchill and roughness sweeps. |
| D4.6 | yes | tests/sverif.rs: fresh_loss_properties_both_types: Manning quadratic scaling, minor K scaling, 2*h/q slopes and exact K=0 |
| D4.7 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks fitted three-point values, falling gain and speed affinity; tests/pump.rs: curve_passes_through_its_points checks one-point fits. |
| D4.8 | yes | tests/pump_inverse.rs: inverse_properties_f64/f32 checks independently authored inputs for inverse round trips, reciprocal slopes and monotonic flow. |
| D4.9 | yes | tests/demand.rs: demand_rises_with_pressure_and_stays_in_range, demand_is_continuous_at_both_limits and emitter_flow_and_slope_are_zero_at_and_below_zero use caller inputs. |
| D4.10 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types: independent volume balance, zero inflow and pattern repetition |
| D4.11 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks monotonic volumes and inverse round trips; tests/tank_curve.rs: constant_area_and_nonfinite_results_both_types checks fresh knots. |
| D4.12 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types: equivalent constant-area curves give matching steps/fill times and endpoint events |
| D4.13 | yes | tests/law.rs: zero_minor_loss_is_the_major_law and positive_minor_loss_is_the_sum_of_parts check fresh f64 inputs; tests/sverif.rs: fresh_f32_derivative_and_composition checks fresh f32 major/minor composition. |
| D4.14 | yes | tests/sverif.rs: call_network and eps_properties_both_types use solve, which checks independent continuity and energy residuals on fresh single-junction trees. |
| D4.15 | yes | tests/sverif.rs: eps_properties_both_types checks step zero against a separate solve and signed volume balance at each step. |
| D4.16 | yes | tests/inp.rs: replay_f64/f32 also runs round_trip on independently authored TEXT, including values, units and node indices. |
=======
| D2.1 | yes | tests/sverif.rs fresh_points_f64/f32: hazen_williams_resistance and loss, 6 and 12 values vs route O |
| D2.2 | yes | tests/sverif.rs fresh_points_f64/f32: reynolds, 6 points vs route O |
| D2.3 | yes | tests/sverif.rs fresh_points: darcy_friction_factor, 6 points at both knots and main range |
| D2.4 | yes | tests/sverif.rs fresh_points: darcy_weisbach_loss loss and slope, 12 values |
| D2.5 | yes | tests/sverif.rs: Colebrook: six calls, factor by 60-digit implicit root and slope by mpmath.diff; fresh_points_f64/f32 |
| D2.6 | yes | tests/sverif.rs: Churchill and Haaland: six calls each against their own 60-digit defining expressions; fresh_points_f64/f32 |
| D2.7 | yes | tests/sverif.rs fresh_points: manning_loss loss and slope, 12 values |
| D2.8 | yes | tests/sverif.rs fresh_points: minor_loss loss and slope, 12 values |
| D2.9 | yes | tests/sverif.rs fresh_points: pump_curve_one_point, 18 values |
| D2.10 | yes | tests/sverif.rs: Three-point fit: six calls including three near-equal flow pairs; all coefficients replayed against route O |
| D2.11 | yes | tests/sverif.rs: Gain and slope: six curves/speeds with c below, equal to and above one; zero-flow finite-slope cases included; fresh_points_f64/f32 |
| D2.12 | yes | tests/sverif.rs: Inverse flow and slope: six fresh calls at heads below shutoff, including zero head and near-shutoff heads, against high-precision inverse power law |
| D2.13 | yes | tests/sverif.rs: pressure_demand: six fresh calls below, at and inside pressure branches; emitter_flow retains six fresh calls; both outputs replayed |
| D2.14 | yes | tests/sverif.rs: tank_area, tank_volume, tank_step: six calls each; area, volume, interior steps and both clamps checked against route O |
| D2.15 | yes | tests/sverif.rs: pattern_factor: six fresh factor/time calls including nonbinary step and long time; independent high-precision floor/modulo indexing |
| D2.16 | yes | tests/sverif.rs: curve_tank_volume and curve_tank_level: six fresh monotone curves each, including knots and final endpoints; the existing independent tank interpolation oracle |
| D2.17 | yes | tests/sverif.rs: tank_fill_time, curve_tank_fill_time and curve_tank_step: six calls each, signed inflows, directional limits, interior steps and both volume clamps |
| D2.18 | yes | tests/sverif.rs: pipe_loss: six signed-flow calls covering every Law with positive minor coefficients; both outputs compared with independent major-plus-minor oracle sums |
| D2.19 | yes | tests/sverif.rs: gga_solve: six fresh two-junction loop networks, all heads and flows replayed against the 60-digit gradient oracle |
| D2.20 | SKIPPED | not checked in this 40-minute row; see finding F1 and follow-up rows |
| D2.21 | yes | tests/sverif.rs: eps_run: six fresh reservoir/tank/junction models, three hydraulic steps with changing demand factors; every head, flow, initial and final level replayed against route O |
| D2.22 | yes | tests/sverif.rs: inp_counts and inp_read: six fresh ASCII texts encoded in TSV, all six supported sections; every count and numeric field, options and open/closed statuses checked |
| D2.23 | yes | tests/inp.rs: flow_unit_factor: fixture replay checks all ten fixed unit variants against the exact-definition oracle; fixed codes are not fresh inputs |
| D2.24 | SKIPPED | tests/sverif.rs: Six fresh SPD solves pass in both types; tests/linalg.rs covers workspace and pivot checks. Integer-size overflow behavior remains SKIPPED in this row |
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
>>>>>>> origin/dev-001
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
| D7.7 | yes | fresh_points.tsv header names script, UTC date, actual mpmath version and bounds; generator normalizes fixture vector indices and excludes numeric fixture/data calls |
| D7.8 | SKIPPED | tools/gate.sh exited 1 at XLL: UDF harness under wine: wineserver mkdir under /run/user/1000/wine failed (read-only filesystem). Every preceding gate check passed; no GATE GREEN is claimed |

## Findings

<<<<<<< HEAD
F1 (grade B): statements still marked SKIPPED were not checked. The edge/property follow-up covers D3 and D4 as listed above; Rows marked partial retain the explicitly listed coverage gaps. Reason: time limit of the row (40 minutes, 30 turns); tools missing are listed below. Proof: the table. No wrong result was found in the 9 functions checked; no C, D or F finding exists, so no test is ignored (`cargo test --offline --test sverif -- --ignored` runs 0 tests).
=======
F1 (grade B): all statements marked SKIPPED above were not checked. Reason: time limit of the row (40 minutes, 30 turns); tools missing are listed below. Proof: the table. No wrong result was found in the fresh numerical calls checked; no C, D or F finding exists, so no test is ignored (`cargo test --offline --test sverif -- --ignored` runs 0 tests).
>>>>>>> origin/dev-001

Fresh route X (fluids/scipy), pump/network route S, tank integration, EPS roots, D2.20 internals and D2.24 size overflow remain SKIPPED.
Tank references reuse tools/oracle/gen_tank_time.py exact-rational calculations; mpmath/numpy came from cached wheels without network access.
Focused replay: seven tests pass in 0.03 seconds. Pyright, Ruff and Rust clippy pass.
Regeneration to a separate target file compares byte-identical with the TSV.

SVERIF: B 2026-12-06 a48ddb5bc50dab8cee4201c1485aca9092840606

Follow-up validation: all 10 focused tests pass with std and no_std, with no ignored tests; strict Clippy and rustfmt pass. The gate passed Rust, Go, C, WebAssembly, Perl, MATLAB and Excel checks, then the final XLL Wine harness could not start: `wineserver: mkdir /run/user/1000/wine/server-802-16224fb: Read-only file system`. Temporary Go lint caches avoided the default read-only caches. No `GATE GREEN` is claimed. Shared argument metadata and existing integration tests replace duplicate checks; partial rows retain the coverage gaps stated above.
