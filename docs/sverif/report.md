# SVERIF report

Current assessment: **B**, recheck 6 at base `2959f1f21a4469969b18a7fda53d20448adc6b6d`.
The sections before recheck 6 are historical evidence, including their counts, grades and gate results.
The recheck 6 register and statement table supersede earlier statuses; no historical gate result is a new gate run.

Base commit: 508ef5b8a39acb594a2598f190af99f6244c39e1 (recheck 3); earlier rechecks: f38dd0d8256aff76567c6f532683be8292e4a7c4

Fresh calls for 31 functions replay in both types (`tests/sverif.rs`). Each has six
calls, rounded to f32 before evaluation. The generator rejects fixture/data duplicates.
Scalar bounds: `256*(eps*abs(o)+tiny)`; network bounds: `16384*(eps*class_max+tiny)`.
Recheck 1 distinguishes successful checks from remaining route and coverage gaps.
No implementation or generated fixture was changed.

The D3 edge matrices and D4 fresh-input properties in `tests/sverif.rs` also run for f64 and f32. Production code is unchanged. Remaining gaps are identified in the table.

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | tests/sverif.rs compiles both Float types and model/result structures; src/model.rs and src/error.rs declarations match G3 and the model scope; workspace tests pass. |
| D1.2 | yes | src/linalg.rs unit tests exercise LDLT in both types; model checks and tests/sverif.rs compile the promised caller-slice interfaces. The former standalone linalg integration-test reference was incorrect. |
| D1.3 | yes | tests/sverif.rs oracle_call compiles the seven spec interfaces for both types; all fresh_points_both_types calls pass. |
| D1.4 | yes | tests/sverif.rs oracle_call compiles pump/demand interfaces for both types; fresh replay passes. |
| D1.5 | yes | tests/sverif.rs oracle_call compiles tank/pattern interfaces for both types; fresh replay passes. |
| D1.6 | yes | tests/sverif.rs solve_network/solve_eps compile Law, GGA and EPS caller buffers for both types; fresh replay passes. |
| D1.7 | yes | tests/inp.rs replay_f64/f32 and exact_unit_definitions exercise the public reader types and functions; workspace tests pass. |
| D1.8 | yes | tests/sverif.rs imports later friction/pump functions through their modules; all both-type calls compile and replay. |
| D1.9 | yes | tests/sverif.rs imports all five tank additions through tank; both-type calls compile and replay. |
| D1.10 | SKIPPED | F1 remains open: PROVENANCE.md classifies solver sources as not read; no permitted upstream inventory is available. No download or solver call was made. |
| D1.11 | yes | README.md scope paragraphs describe pipes-only solving, dense small/medium networks, fixed steps and the six-section reader; PLAN.md scope cuts remain explicit. |
| D1.12 | yes | grep of todo!/unimplemented!/panic! in src/ found none; tools/check_specs.py ran (see gate); public-function docs lint ok |
| D1.13 | yes | Cargo.toml has libm only; src/lib.rs forbids unsafe and selects no_std; gate checks std/no_std, clippy and the microcontroller build. No alloc/Vec/Box use in src. |
| D2.1 | yes | tests/sverif.rs fresh_points_both_types: hazen_williams_resistance and loss, 6 and 12 values vs route O |
| D2.2 | yes | tests/sverif.rs fresh_points_both_types: reynolds, 6 points vs route O |
| D2.3 | yes | tests/sverif.rs fresh_points_both_types: darcy_friction_factor, 6 points at both knots and main range |
| D2.4 | yes | tests/sverif.rs fresh_points_both_types: darcy_weisbach_loss loss and slope, 12 values |
| D2.5 | yes | tests/sverif.rs: Colebrook: six calls, factor by 60-digit implicit root and slope by mpmath.diff; fresh_points_both_types |
| D2.6 | yes | tests/sverif.rs: Churchill and Haaland: six calls each against their own 60-digit defining expressions; fresh_points_both_types |
| D2.7 | yes | tests/sverif.rs fresh_points_both_types: manning_loss loss and slope, 12 values |
| D2.8 | yes | tests/sverif.rs fresh_points_both_types: minor_loss loss and slope, 12 values |
| D2.9 | yes | tests/sverif.rs fresh_points_both_types: pump_curve_one_point, 18 values |
| D2.10 | yes | tests/sverif.rs: Three-point fit: six calls including three near-equal flow pairs; all coefficients replayed against route O |
| D2.11 | yes | tests/sverif.rs: Gain and slope: six curves/speeds with c below, equal to and above one; zero-flow finite-slope cases included; fresh_points_both_types |
| D2.12 | yes | tests/sverif.rs: Inverse flow and slope: six fresh calls at heads below shutoff, including zero head and near-shutoff heads, against high-precision inverse power law |
| D2.13 | yes | tests/sverif.rs: pressure_demand: six fresh calls below, at and inside pressure branches; emitter_flow retains six fresh calls; both outputs replayed |
| D2.14 | yes | tests/sverif.rs: tank_area, tank_volume, tank_step: six calls each; area, volume, interior steps and both clamps checked against route O |
| D2.15 | yes | tests/sverif.rs: pattern_factor: six fresh factor/time calls including nonbinary step and long time; independent high-precision floor/modulo indexing |
| D2.16 | yes | tests/sverif.rs: curve_tank_volume and curve_tank_level: six fresh monotone curves each, including knots and final endpoints; the existing independent tank interpolation oracle |
| D2.17 | yes | tests/sverif.rs: tank_fill_time, curve_tank_fill_time and curve_tank_step: six calls each, signed inflows, directional limits, interior steps and both volume clamps |
| D2.18 | yes | tests/sverif.rs: pipe_loss: six signed-flow calls covering every Law with positive minor coefficients; both outputs compared with independent major-plus-minor oracle sums |
| D2.19 | yes | tests/sverif.rs: gga_solve: six fresh two-junction loop networks, all heads and flows replayed against the 60-digit gradient oracle |
| D2.20 | yes | src/gga.rs:215-251 initializes open flows to area (1 m/s), floors slopes at max(sqrt(eps)*largest, MIN_POSITIVE), and requires change and last <= tolerance. Existing slope_floor_uses_largest_open_derivative passes. |
| D2.21 | yes | tests/sverif.rs: eps_run: six fresh reservoir/tank/junction models, three hydraulic steps with changing demand factors; every head, flow, initial and final level replayed against route O |
| D2.22 | yes | tests/sverif.rs: inp_counts and inp_read: six fresh ASCII texts encoded in TSV, all six supported sections; every count and numeric field, options and open/closed statuses checked |
| D2.23 | yes | tests/inp.rs: flow_unit_factor: fixture replay checks all ten fixed unit variants against the exact-definition oracle; fixed codes are not fresh inputs |
| D2.24 | yes | Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. work_len_matches_checked_integer_sizes_and_overflow_stays_outside passes: representable sizes agree with a checked integer expression; overflow counts are outside the documented domain and no overflow return is promised. Six fresh SPD replays pass in both types. |
| D3.1 | yes | tests/sverif.rs: every_nonfinite_argument_f64/f32 checks each scalar and nested float field; eps_properties_both_types covers EPS pattern and time steps. |
| D3.2 | yes | tests/sverif.rs: finite_edge_matrix_both_types: each argument alone at signed zero, -1, signed smallest subnormal and signed largest finite; domain errors distinguished from NoValue; successful outputs checked finite |
| D3.3 | yes | tests/sverif.rs: first_invalid_argument_across_the_matrix; tests/law.rs: invalid_inputs_and_check_order. |
| D3.4 | yes | Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. per_function_result_overflow_both_types (R2-2) and representable_loss_survives_resistance_overflow pass in f32 and f64. |
| D3.5 | yes | tests/sverif.rs: representable_loss_survives_resistance_overflow: independent velocity-form loss for a tiny pipe; finite_edge_matrix_both_types includes maximum length |
| D3.6 | yes | Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. one_sided_knot_slopes_and_exponent_one_zero_flow (R2-2) checks one-sided slopes at the knots in both types; tests/darcy.rs friction_continuous_at_knots passes. |
| D3.7 | yes | Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. colebrook_endpoint_domains (R2-2) checks the roughness and Re endpoint domains in both types. |
| D3.8 | yes | tests/sverif.rs: finite_edge_matrix_both_types; tests/friction_explicit.rs: replay_and_properties_f64/f32 checks the Haaland positive-t condition. |
| D3.9 | yes | tests/sverif.rs: finite_edge_matrix_both_types; fresh_loss_properties_both_types: zero K, positive-only parameters and coefficient scaling |
| D3.10 | yes | Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. near_equal_head_fits (R2-2) checks near-equal-head three-point fits in both types. |
| D3.11 | yes | Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. one_sided_knot_slopes_and_exponent_one_zero_flow (R2-2) checks the exact exponent-one zero-flow slope; tests/pump.rs slope_at_zero_flow covers the other exponents. |
| D3.12 | yes | tests/pump_inverse.rs: fixture_rows_f64/f32 checks shutoff errors; tests/sverif.rs matrices validate inverse parameters. |
| D3.13 | yes | tests/demand.rs: demand_is_continuous_at_both_limits and emitter_flow_and_slope_are_zero_at_and_below_zero; existing demand replays check endpoints. |
| D3.14 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks inward/outward and crossing steps at both limits. |
| D3.15 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks period repetition; tests/tank.rs replays cover pattern boundaries. |
| D3.16 | yes | Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. curve_errors_come_before_query_errors (R2-2) checks short, duplicate and decreasing curves before query errors. |
| D3.17 | yes | tests/sverif.rs: finite_edge_matrix_both_types covers zero inflow and fresh_storage_and_pump_properties_both_types checks zero-flow steps and endpoint events. |
| D3.18 | yes | tests/gga.rs: errors_and_slice_names checks the closed-pipe island and fixture_networks_conserve_flow_and_head checks fixed-to-fixed pipes. |
| D3.19 | yes | Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. topology_validation_names_the_first_field (R2-2) checks topology validation and the first named field; tests/gga.rs and tests/eps.rs check the buffers. |
| D3.20 | yes | tests/gga.rs: errors_and_slice_names checks NoConvergence { iterations: 1 } and callback error propagation. |
| D3.21 | yes | tests/sverif.rs: eps_properties_both_types checks full tank clamping with continuing flow and rejects invalid steps, step durations and patterns. |
| D3.22 | yes | Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. reader_lexical_and_error_cases (R2-2) checks reader lexical and error cases; tests/inp.rs replay_f64/f32 and planted_error_lines pass. |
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
| D5.1 | partial | F1, recheck 4 (merged base): capi/tests/replay.rs replays 21 functions in f64 and f32 against the core, error rows included: the 18 of R2-3 plus pump_curve_three_points, pipe_loss and flow_unit_factor from values.tsv (`structured()`). The merged file has no `data_table()`: pump_flow_at_head, tank_fill_time and the four curve_tank functions are in EXCLUDED with the reason that capi/tests/smoke.c replays their tests/data rows through the C header in f64 and f32. Four functions stay in EXCLUDED with a reason each: inp_counts, inp_read (rows name input files decoded only by tests/common/mod.rs of the core crate), gga_solve and eps_run (one entry of a solved network or run). The statement asks for a replay of every name, so these four stay open. |
| D5.2 | yes | capi/tests/mutants_1_fault_of.rs every_kind_name_keeps_its_numeric_kind_with_position_bits checks kinds 0-8 and high position bits; C smoke checks version. |
| D5.3 | yes | F1, recheck 3 fix: capi/tests/mutants_1_fault_of.rs checks Singular, Parse, zeroed success detail and null detail through C calls, and `gga_solve_no_convergence_keeps_outputs_and_success_zeroes_the_detail` calls rm_fluidnetwork_gga_solve with an iteration limit of 1: the code is RM_FLUIDNETWORK_NO_CONVERGENCE and detail.found is the iteration count (1), with field `iterations`. |
| D5.4 | yes | F1, recheck 3 fix: capi/tests/mutants_1_fault_of.rs checks sentinels and zeroed detail for gain/pipe, law, ldlt_solve and inp_counts, and now for gga_solve (NoConvergence keeps heads, flows and stats; success zeroes a junk detail and writes finite heads), eps_run (negative hydraulic step keeps heads and flows; success zeroes the detail) and inp_read (Parse keeps the tables and options; success zeroes the detail and writes every table entry). |
| D5.5 | yes | wasm workspace given_catalogue_when_checked_then_matches_c_exports and both given_all_functions_when_called_then_core_bits tests pass; Node replay checks every catalogue index in both precisions. |
| D5.6 | yes | wasm both-precision all-functions Rust tests pass; Node replay compares native core bits for every fixture function/output. |
| D5.7 | yes | wasm all-functions tests and Node replay include structural functions and both precisions; check-types.mjs compiles the public interface. |
| D5.8 | yes | wasm both-precision all-functions tests and Node replay cover the remaining catalogue; fixture stream requires every function index. |
| D5.9 | yes | F1, fix R3-2: wasm/tests/replay.mjs checks FluidNetworkError (status, code, input, reason, message) in f64 and f32 for every reachable core kind: invalid_input (emitter_flow, reynolds, hazen_williams_loss), Singular (ldlt_solve of a zero 1x1 matrix: junction), NoConvergence (gga_solve of a one-pipe network with max_iterations 1: iterations; the same network with a limit of 50 converges), NoValue (reynolds with a result that overflows the type: empty input) and Parse (inp_counts of data before a section: line), and BAD_CALL for an unknown function name. Not reachable from Node: NULL_POINTER (the wrapper passes no pointer; the module owns its argument, result and detail buffers), PANIC (the lint table denies panic, unwrap_used and indexing_slicing, and the wasm module has no unwind catch: a panic would trap as a WebAssembly RuntimeError, not return status 7) and UNKNOWN_ERROR (capi fault_of gives it only to a core kind without a C code; every variant of the non_exhaustive Error has one); replay.mjs checks only their distinct STATUS values. |
| D5.10 | yes | Go headloss replay test covers the eleven numerical functions in both precisions; gate go test -race exercises the package. |
| D5.11 | yes | Go demand_test.go, pump_test.go and tank_test.go replays cover both precisions; gate go test -race exercises the package. |
| D5.12 | yes | Go model/linalg/gga/eps/inp tests exercise structural APIs and both-type fixture replays; gate go test -race exercises the package. |
| D5.13 | yes | Go model_test.go checks nodes, validation and defaults; inp_part5_test.go checks law dispatch; gate go test -race exercises the package. |
| D5.14 | yes | Go TestErrors checks every typed error field, text, errors.Is and errors.As; solver/parser tests exercise returned errors. The replay helper still lacks a NoConvergence branch. |
| D5.15 | yes | F1, recheck 3 (R3-3): python/tests/test_replay.py ran with both environment variables set (command in "Recheck 3: Python runtime replay"): 4 passed. All 34 functions replay in f64 and in f32, 1598 of 1598 rows each, with equal bits, status and detail. |
| D5.16 | yes | F1, recheck 3 (R3-3): the eight mappings (kinds 1 to 8) passed a Python check of class, base, kind, kind name, status and position; kinds 1, 2, 4 and 5 also cross ctypes in the fixture replay; a missing library raises LibraryNotFoundError (OSError). See "Recheck 3: Python runtime replay". |
| D5.17 | partial | F1, recheck 3: C exclusions are listed with reasons, wasm and Go inventories are recorded below; the Python runtime replay ran (R3-3, D5.15). Go `errorMatches` has no NoConvergence branch, so the row stays partial. |
| D6.1 | partial | F1, recheck 3: public_item_inventory_matches_report (R2-5) passes. It records model::work_len without an Errors section and no units statement in demand, eps, gga and tank. R3-4: the per-item crosswalk (114 types, fields, constants, functions and methods; test public_types_fields_constants_and_examples_crosswalk_matches_report) lists 71 items without a units statement, 69 without a range statement and 3 functions or methods without an Errors section. The docs keep these gaps. |
| D6.2 | yes | Read spec citation blocks: all 16 specs use locator missing and read none, consistent with PROVENANCE.md. No direct reading or fabricated source locator is claimed. |
| D6.3 | partial | F1, recheck 3: the f32 rule is stated per binding and for the core trait (section below); no per-function precision statement was found in the docs. R3-4: the crosswalk states for each of the 39 functions and methods whether its docs have a precision statement; none has one. |
| D6.4 | partial | F1, recheck 3: each of the 34 pub fn has a Rust doctest (R2-5 inventory); R3-4: the crosswalk lists 14 types, fields and constants with no doctest that names them, and maps capi/examples/example.c and wasm/js/example.mjs to the 4 public functions they call; 30 of 34 public functions have no C or Node example call. |
| D6.5 | yes | README.md solver/EPS/reader paragraphs state dense small/medium scope, caller data, fixed clamped steps and unchanged input units, and expressly disclaim network adequacy. |
| D7.1 | yes | tools/check_fixtures.py: 13 files match MANIFEST. Read fresh_points.py: no crate calls; regeneration with mpmath 1.4.1 compares byte-identical via cmp. |
| D7.2 | yes | R2-6: per-function bound, scale class and measured headroom are recorded in "Bound audit (R2-6)" (tests/sverif.rs bound_audit_records_each_scale_and_every_mismatch); the spec rows use the same k (eps scale + tiny) form. Unresolved mismatches: none. |
| D7.3 | yes | F1, fix R3-5: the scalar S retry (16 functions, 96 fresh calls) is now generator output (`#S` rows of tests/sverif/generated/fresh_points.tsv, written by tools/sverif/fresh_points.py) and tests/sverif.rs fresh_route_s_agrees_with_fresh_o_for_scalar_functions checks O and S within 1e-40 * max(abs(o), 1e-100) by exact decimal arithmetic. gga_solve and eps_run keep the fresh scipy S rows. route_s_coverage_is_recorded_for_every_function checks that every other function has an explicit S exception in "Route coverage (R2-6)". |
| D7.4 | yes | No fresh X is claimed for reader/EPS/composite laws; missing package routes and component-only checks are explicitly distinguished below. |
| D7.5 | yes | R2-6: no ignored test exists (scanned by route_coverage_and_ignored_tests_are_recorded); each function has route evidence or a named exception in "Route coverage (R2-6)". |
| D7.6 | yes | R2-6: tests/sverif.rs isolated_harness_rejects_wrong_signs_slopes_branches_and_unstable_forms rejects wrong signs, wrong slopes, wrong friction-law and flow-regime branches, another pipe law and f32-arithmetic forms at the replay bound in both types, with no production change; tests/replay_guard.rs keeps the unstable resistance and three-point checks. |
| D7.7 | yes | fresh_points.tsv header names script, UTC date, actual mpmath version and bounds; generator normalizes fixture vector indices and excludes numeric fixture/data calls |
| D7.8 | yes | F2 closed by R2-6: matlab/tests/test_pkg.m packages into the first writable temporary folder outside the checkout, so a repository-local TMPDIR is skipped. The builder check is unchanged and its checkout-output rejection test still runs. tools/gate.sh ends with GATE GREEN under a repository-local TMPDIR. |

## Findings

F1 (grade B, open): the original coverage finding remains open for every partial or SKIPPED coverage row above.
Fresh O replay and D3/D4 property additions pass; D1 API compile checks, D2.20 inspection,
C metadata, wasm replay, Go tests, citation declarations and release scope checks are closed with the row evidence.
This is a validation-coverage finding; no new production defect was demonstrated and no implementation was fixed.
There were no ignored tests to turn on, and no failing numerical test to keep ignored.
Follow-ups must add the missing checks rather than invent an ignored regression name.

Recheck 3 closes D2.24, D3.4, D3.6, D3.7, D3.10, D3.11, D3.16, D3.19 and D3.22 (yes, evidence in
the table). F1 stays open with grade B for D1.10, D5.1, D5.9, D5.17, D6.1,
D6.3, D6.4 and D7.3. The recheck 3 C fix closes D5.3 and D5.4; R3-3 closes D5.15 and D5.16 (Python runtime replay).
No ignored test exists and no numerical defect was found.

Recheck 4 (after the R3 fix rows): D5.9 (R3-2), D5.15 and D5.16 (R3-3), D5.3 and D5.4 (R3-1) and D7.3
(R3-5) are closed (yes, evidence in the table). F1 stays open with grade B for D1.10 (SKIPPED), D5.1,
D5.17, D6.1, D6.3 and D6.4 (partial). See "Recheck 4".

F2 (closed): R2-6 changed matlab/tests/test_pkg.m to take its temporary output outside the checkout when TMPDIR is repository-local; build_pkg still rejects checkout output. The gate is green.

## Bound audit (R2-6)

`tests/sverif.rs` (`bound_audit_records_each_scale_and_every_mismatch`) replays the six fresh points of each function in f64 and f32 and records the bound per output. The bound of output i is `k*(eps*scale+tiny)`; the scale is `abs(o)` for a scalar output, and the largest magnitude of the output class for a network (gga_solve classes: flows, heads; eps_run classes: per the solver output layout). The spec rows name the same form ("the bound k (eps scale + tiny)"); this audit does not use a broad bound as proof: the last two columns give the largest measured error in units of `eps*scale+tiny`, so the headroom of each k is visible.

| function | k | scale | largest f64 error | largest f32 error |
|---|---|---|---|---|
| hazen_williams_resistance | 256 | abs(o) | 7.3 | 1.4 |
| hazen_williams_loss | 256 | abs(o) | 10.4 | 1.9 |
| reynolds | 256 | abs(o) | 0.9 | 0.8 |
| darcy_friction_factor | 256 | abs(o) | 1.0 | 0.4 |
| darcy_weisbach_loss | 256 | abs(o) | 2.7 | 3.0 |
| manning_loss | 256 | abs(o) | 1.4 | 1.6 |
| minor_loss | 256 | abs(o) | 1.8 | 1.5 |
| pump_curve_one_point | 256 | abs(o) | 0.9 | 0.4 |
| emitter_flow | 256 | abs(o) | 0.8 | 0.5 |
| colebrook_friction_factor | 256 | abs(o) | 3.0 | 1.6 |
| churchill_friction_factor | 256 | abs(o) | 3.0 | 5.4 |
| haaland_friction_factor | 256 | abs(o) | 1.2 | 1.6 |
| pump_curve_three_points | 256 | abs(o) | 1.0 | 0.8 |
| pump_gain | 256 | abs(o) | 0.7 | 0.9 |
| pump_flow_at_head | 256 | abs(o) | 4.2 | 12.9 |
| pressure_demand | 256 | abs(o) | 0.0 | 1.0 |
| tank_area | 256 | abs(o) | 0.7 | 0.7 |
| tank_volume | 256 | abs(o) | 0.7 | 0.7 |
| tank_step | 256 | abs(o) | 0.0 | 0.3 |
| tank_fill_time | 256 | abs(o) | 0.9 | 1.0 |
| pattern_factor | 256 | abs(o) | 0.0 | 0.0 |
| curve_tank_volume | 256 | abs(o) | 0.0 | 0.2 |
| curve_tank_level | 256 | abs(o) | 0.9 | 0.2 |
| curve_tank_fill_time | 256 | abs(o) | 0.0 | 0.3 |
| curve_tank_step | 256 | abs(o) | 0.0 | 0.5 |
| pipe_loss | 256 | abs(o) | 3.1 | 1.4 |
| gga_solve | 16384 | class max | 551.7 | 526.7 |
| eps_run | 16384 | class max | 147.7 | 144.4 |
| inp_counts | 256 | abs(o) | 0.0 | 0.0 |
| inp_read | 256 | abs(o) | 0.0 | 0.5 |
| ldlt_solve | 256 | abs(o) | 0.8 | 0.5 |
Unresolved mismatches: none. No function needs more than its k in either type. The network functions use the class scale; their largest measured errors (gga_solve near 550, eps_run near 150) stay well inside 16384, and a scalar per-element scale is not claimed for them. No tolerance was widened.

The isolated harness `isolated_harness_rejects_wrong_signs_slopes_branches_and_unstable_forms` applies the same bound to deliberately wrong outputs built in the test (no production change): every nonzero point with all outputs negated (181 per type), each slope output halved and off by 1e-3 (78 per type), the other friction laws and the other flow regime for the friction factors and another pipe law for pipe_loss (52 per type), and the same calls in f32 arithmetic against the f64 bound (156 rejected; points whose f32 result equals the f64 result are not counted). Each wrong result is rejected; the unchanged results are accepted.

## Route coverage (R2-6)

O: fixture route O (and the fixture header's route S) in the module test; fresh O in `tests/sverif.rs`. X: the spec x column. P: the module test properties. S beyond the fixture header: the scipy roots of `route_s_scipy_network_and_eps_roots_agree`, and the `#S` rows (route S of tools/oracle/formulas.py at 100 digits on the fresh inputs) of `fresh_route_s_agrees_with_fresh_o_for_scalar_functions`. Each row has `S: fresh` or `S exception:`; `route_s_coverage_is_recorded_for_every_function` checks this against the generator rows.

| function | evidence |
|---|---|
| hazen_williams_resistance | O: tests/headloss.rs, fresh; S: fresh (6 #S rows); X: numpy x column; P: tests/headloss.rs |
| hazen_williams_loss | O: tests/headloss.rs, fresh; S: fresh (6 #S rows); X: numpy x column; P: tests/headloss.rs (odd, slope n h / q) |
| reynolds | O: tests/darcy.rs, fresh; S: fresh (6 #S rows); X: fluids x column; P: tests/darcy.rs |
| darcy_friction_factor | O: tests/darcy.rs, fresh; S: fresh (6 #S rows); X: fluids x column; P: tests/darcy.rs |
| darcy_weisbach_loss | O: tests/darcy.rs, fresh; S: fresh (6 #S rows); X: numpy x column; P: tests/darcy.rs |
| manning_loss | O: tests/manning.rs, fresh; S: fresh (6 #S rows); X: fluids x column; P: tests/manning.rs |
| minor_loss | O: tests/minor.rs, fresh; S: fresh (6 #S rows); X: fluids x column; P: tests/minor.rs |
| emitter_flow | O: tests/demand.rs, fresh; S: fresh (6 #S rows); X: numpy x column; P: tests/demand.rs |
| pressure_demand | O: tests/demand.rs, fresh; S: fresh (6 #S rows); X: numpy x column; P: tests/demand.rs |
| colebrook_friction_factor | O: tests/colebrook.rs, fresh (mpmath findroot of the implicit equation in tools/sverif/fresh_points.py); X: fluids Colebrook; P: tests/colebrook.rs; S exception: formulas.py has no colebrook_friction_factor_s, so only the fixture header S |
| churchill_friction_factor | O: tests/friction_explicit.rs, fresh (closed form written in tools/sverif/fresh_points.py); X: fluids Churchill_1977; P: tests/friction_explicit.rs; S exception: explicit formula with no second route S in formulas.py |
| haaland_friction_factor | O: tests/friction_explicit.rs, fresh (closed form written in tools/sverif/fresh_points.py); X: fluids Haaland; P: tests/friction_explicit.rs; S exception: explicit formula with no second route S in formulas.py |
| pump_curve_one_point | O: tests/pump.rs, fresh; S: fresh (6 #S rows); X: numpy x column; P: tests/pump.rs |
| pump_curve_three_points | O: tests/pump.rs, fresh; S: fresh (6 #S rows, independent exponent root); X: numpy x column; P: tests/pump.rs, tests/replay_guard.rs |
| pump_gain | O: tests/pump.rs, fresh; S: fresh (6 #S rows); X: numpy x column; P: tests/pump.rs |
| pump_flow_at_head | O: tests/pump_inverse.rs, fresh; X: numpy x column and fresh X_numpy_scipy rows; P: tests/pump_inverse.rs; S exception: formulas.py has no pump_flow_at_head_s; the fresh scipy brentq root is the second route |
| tank_area | O: tests/tank.rs, fresh; S: fresh (6 #S rows, mpmath.quad); X: numpy x column; P: tests/tank.rs |
| tank_volume | O: tests/tank.rs, fresh; S: fresh (6 #S rows, mpmath.quad); P: tests/tank.rs; exception: no x column in the spec (closed form only) |
| tank_step | O: tests/tank.rs, fresh; S: fresh (6 #S rows, volume form); P: tests/tank.rs; exception: no x column (exact or clamped values) |
| pattern_factor | O: tests/tank.rs, fresh; S: fresh (6 #S rows, exact rationals); P: tests/tank.rs; exception: no x column (exact or clamped values) |
| curve_tank_volume | O: tests/tank_curve.rs, fresh; X: numpy.interp; P: tests/tank_curve.rs; S exception: fresh O is the exact-rational interpolation of gen_tank_time; formulas.py has no route S |
| curve_tank_level | O: tests/tank_curve.rs, fresh; X: numpy.interp; P: tests/tank_curve.rs; S exception: fresh O is the exact-rational interpolation of gen_tank_time; formulas.py has no route S |
| tank_fill_time | O: tests/tank_time.rs, fresh; X: numpy; P: tests/tank_time.rs; S exception: fresh O is the exact-rational tank oracle of gen_tank_time; formulas.py has no route S |
| curve_tank_fill_time | O: tests/tank_time.rs, fresh; X: numpy.interp; P: tests/tank_time.rs; S exception: fresh O is the exact-rational tank oracle of gen_tank_time; formulas.py has no route S |
| curve_tank_step | O: tests/tank_time.rs, fresh; X: numpy.interp; P: tests/tank_time.rs; S exception: fresh O is the exact-rational tank oracle of gen_tank_time; formulas.py has no route S |
| pipe_loss | O: tests/law.rs, fresh; P: tests/law.rs (sum of parts); exception: X only through the part functions; S exception: S only through the part functions (hazen_williams_loss, darcy_weisbach_loss, manning_loss, minor_loss) |
| gga_solve | O: tests/gga.rs, fresh; S: fresh scipy root (S_scipy_roots rows); X: scipy.optimize.root x column; P: tests/gga.rs |
| eps_run | O: tests/eps.rs, fresh; S: fresh scipy root (S_scipy_roots rows); P: tests/eps.rs; exception: no offline X package |
| inp_counts | O: tests/inp.rs, fresh; P: tests/inp.rs; exception: no offline X reader; S exception: text reader, no numeric route S |
| inp_read | O: tests/inp.rs, fresh; P: tests/inp.rs; exception: no offline X reader; S exception: text reader, no numeric route S |
| ldlt_solve | O: fresh (mpmath lu_solve); P: src/linalg.rs unit tests; exception: seed function without a spec, so no X column; S exception: no second linear solver route |
| version | exception: metadata string, no numeric route; S exception: no numeric value |
| work_len | exception: integer size; checked against a checked integer expression in tests/sverif.rs; S exception: exact integer |
| flow_unit_factor | exception: unit constant of the reader; covered through tests/inp.rs; S exception: fresh S not generated (fixture header S of flow_unit_factor_s only) |
| check_slices | exception: validation only; covered by the topology validation test in tests/sverif.rs; S exception: no numeric value |

Ignored tests: none. `route_coverage_and_ignored_tests_are_recorded` scans tests/, src/, capi/tests/, capi/src/ and wasm/src/ for an ignore attribute; a future ignored test must have a line here naming it and an open finding. Finding F3 is repaired: `tank_cmix_step_near_zero_net_flow_f64` and `_f32` run and pass.


## Binding replay coverage (fix 3, read on the base)

Surfaces on the base: capi, go, python, wasm, perl, matlab, excel and excel-xll. Recheck 1 reads the C/Go/Python replay inventories and wasm replay, and executes the declared gate. The per-statement table above controls the result; the inventory alone does not close a check.

Uncovered functions per replay test:

- capi (`capi/tests/replay.rs`, `table()`, `structured()`, `data_table()`): recheck 3 fix replays 27 functions, f64 and f32: the 18 of recheck 2 plus pump_curve_three_points, pipe_loss, flow_unit_factor, pump_flow_at_head, tank_fill_time, curve_tank_volume, curve_tank_level, curve_tank_step and curve_tank_fill_time. The flow_unit_factor error row (code 10) names `code` in the fixture; the C detail names the parameter `units`, and the replay expects `units`. Explicit exclusions (the `EXCLUDED` table, with a reason each, and a test that every function of values.tsv and the tests/data files is replayed or excluded): inp_counts, inp_read, gga_solve, eps_run. inp_counts and inp_read have error and sentinel tests in `capi/tests/mutants_1_fault_of.rs`; gga_solve and eps_run have sentinel, NoConvergence and success tests there and checks in `capi/tests/smoke.c`.
- go (`go/replay_test.go` and the per-module replay tests): every function with a fixture row is replayed. Uncovered by a fixture replay: work_len, check_slices, ldlt_solve (these have their own non-replay tests).
- python (`python/tests/test_replay.py`, `FUNCTIONS`): lists all 34 functions and `test_every_function_covered` checks that both precisions have every index. None uncovered by the table. Recheck 3 (R3-3) ran it: 34 functions in f64 and in f32, no function uncovered.

Uncovered error variants:

- capi: `expected()` maps InvalidInput (position by name, with alternatives for tank), NoValue; other variants stay "not in the table" in the replay. Singular (ldlt_solve), Parse (inp_counts) and zeroed success detail and null detail are checked by C calls in `mutants_1_fault_of.rs`. NoConvergence has no cheap reachable C call in that file: its detail (iterations in `found`, `set` bit 2) is checked through `fault_of` only. Panic (7) and unknown (8) are ABI-only: `smoke.c` checks their decoding, and does not claim that a kind-name check triggers the failure path.
- go: `errorMatches` handles InvalidInput, Parse, Singular and, as its fall-through, NoValue. NoConvergence has no branch and would be read as NoValue.
- python: `compare_row` compares status and detail of fixture rows, and recheck 3 (R3-3) ran the per-variant check: all eight exception mappings passed (see "Recheck 3: Python runtime replay").

## The f32 rule in the docs

- Core crate: each public function computes in the caller's type T (f32 or f64) through the `Float` trait; it does not compute in f64 and round once.
- docs/c-api.md and docs/python.md: the `_f32` twins call the native f32 core path; python.md says "native single precision computation".
- docs/wasm.md: the f32 entry rounds the inputs to f32, computes in f32, and widens the result to f64.
- docs/go.md and `go/float.go`: float32 abs, floor and sqrt are exact; powf, ln, ln1p, log10 and exp compute in f64 and round once. Go is the only binding that computes in f64 and rounds once; its results are not bit-identical to Rust.
- docs/perl.md and docs/matlab.md: native f32 in the caller's type; MATLAB says it is not a double computation rounded.

## Public item documentation inventory (recheck 2, F1, D1.10, D6.1, D6.3, D6.4)

Checked inventory: `tests/sverif.rs` `public_item_inventory_matches_report` counts, in each `src/*.rs`
file, the lines that start with `pub fn`, `/// # Errors` and `/// # Examples`, and compares them with the
table. The check reads only this repository. It does not run or read any solver source.

| Module | pub fn | Errors section | Examples section |
|---|---|---|---|
| darcy | 6 | 6 | 6 |
| demand | 2 | 2 | 2 |
| eps | 1 | 1 | 1 |
| gga | 1 | 1 | 1 |
| headloss | 2 | 2 | 2 |
| inp | 3 | 3 | 3 |
| law | 1 | 1 | 1 |
| linalg | 1 | 1 | 1 |
| manning | 1 | 1 | 1 |
| minor | 1 | 1 | 1 |
| model | 2 | 1 | 2 |
| pump | 4 | 4 | 4 |
| tank | 9 | 9 | 9 |

Missing entries recorded by the check:

- Errors: `model::work_len` has no Errors section (1 of 34 scoped functions).
- Examples: none missing. Each example is a Rust doctest; the gate runs the doctests.
- Units, range and precision: the check does not parse the prose. The `units` word appears in the docs of
  darcy, headloss, inp, law, linalg, manning, minor, model and pump only. The modules demand, eps, gga and
  tank have no such word. Their dimensional fields, range statements and precision statements are
  unverified gaps, not a claim of completeness. The f32 rule is stated in the section above.

Upstream inventory: PROVENANCE.md classifies solver sources as not read, and the provenance rule forbids
reading or running them. No upstream function is classified here. The upstream inventory is unavailable and
stays explicit; no completeness is claimed. Citation locators that were not read stay missing.

Compiling examples and the public items they show:

- Rust doctests: one per `pub fn` above, 34 items; each shows its own function only.
- C: `capi/examples/example.c` is built by the gate with `-Werror`; the report does not list the items it calls.
- Node: `wasm/js/example.mjs` runs in the gate; `wasm/tests/check-types.mjs` checks the typings.
- Remaining gaps: listed per item in the crosswalk below. There are no ignored tests.

### Per-item crosswalk (recheck 3, R3-4, F1, D6.1, D6.3, D6.4)

Checked inventory: `tests/sverif.rs` `public_types_fields_constants_and_examples_crosswalk_matches_report`
builds the block below from `src/*.rs`, `capi/examples/example.c` and `wasm/js/example.mjs` and requires
the report to contain it unchanged. The items are each `pub fn` (free function), `pub fn` in an `impl`
(method), `pub struct`, `pub enum` and `pub trait` (type), `pub const` and each `pub` field, including the
`codes!` and `record!` items of src/inp.rs. Enum variants, their fields and the `Float` trait methods are
not listed. The checks are word matches on the item's own doc text (code blocks removed), not a reading of
the prose:

- Units: one of `(m)`, `(m^`, `(m,`, `m/s`, `(s)`, `(s/`, `(m/s`, `unit`, `dimensionless`.
- Range: one of `greater than`, `less than`, `at least`, `at most`, `finite`, `range`, `positive`,
  `negative`, `between`, `from 1`, `from 0`.
- Errors: a `# Errors` heading; only for functions and methods (`-` elsewhere).
- Precision: one of `precision`, `rounding`, `rounds`, `ulp`, `relative error`, `accura`, `bit-identical`,
  `error bound`; only for functions and methods. The crate-wide f32 rule above is not a per-item statement.
- Example: a function or method has a `# Examples` doctest. A type, constant or field has an example when
  its name (a field: `.name`, `name:` or `name,`) occurs in a doctest code block of `src/*.rs`. A field
  name that another type shares can match that type's doctest, so a field `yes` is an upper bound.

A `no` is a gap in the docs; src/ docs are not changed in this row.

| Item | Kind | Units | Range | Errors | Precision | Example |
|---|---|---|---|---|---|---|
| `darcy::reynolds` | fn | yes | yes | yes | no | yes |
| `darcy::darcy_friction_factor` | fn | no | yes | yes | no | yes |
| `darcy::darcy_weisbach_loss` | fn | yes | yes | yes | no | yes |
| `darcy::colebrook_friction_factor` | fn | no | yes | yes | no | yes |
| `darcy::churchill_friction_factor` | fn | no | yes | yes | no | yes |
| `darcy::haaland_friction_factor` | fn | no | yes | yes | no | yes |
| `demand::emitter_flow` | fn | yes | yes | yes | no | yes |
| `demand::pressure_demand` | fn | yes | yes | yes | no | yes |
| `eps::EpsModel` | type | yes | no | - | - | yes |
| `eps::EpsModel.junctions` | field | no | no | - | - | yes |
| `eps::EpsModel.reservoirs` | field | no | no | - | - | yes |
| `eps::EpsModel.tanks` | field | no | no | - | - | yes |
| `eps::EpsModel.pipes` | field | no | no | - | - | yes |
| `eps::EpsModel.law` | field | no | no | - | - | yes |
| `eps::EpsModel.pattern` | field | no | no | - | - | yes |
| `eps::EpsModel.pattern_step` | field | no | no | - | - | yes |
| `eps::EpsModel.hydraulic_step` | field | no | no | - | - | yes |
| `eps::EpsModel.steps` | field | no | no | - | - | yes |
| `eps::EpsBuffers` | type | no | no | - | - | yes |
| `eps::EpsBuffers.work` | field | no | yes | - | - | yes |
| `eps::EpsBuffers.junctions` | field | no | no | - | - | yes |
| `eps::EpsBuffers.fixed` | field | no | no | - | - | yes |
| `eps::EpsResults` | type | no | no | - | - | yes |
| `eps::EpsResults.heads` | field | no | no | - | - | yes |
| `eps::EpsResults.flows` | field | no | no | - | - | yes |
| `eps::EpsResults.levels` | field | no | no | - | - | yes |
| `eps::eps_run` | fn | no | yes | yes | no | yes |
| `error::Error` | type | no | no | - | - | no |
| `float::Float` | type | no | no | - | - | no |
| `gga::gga_solve` | fn | yes | yes | yes | no | yes |
| `headloss::HW_K_SI` | const | yes | no | - | - | no |
| `headloss::HW_RADIUS_EXPONENT` | const | no | no | - | - | no |
| `headloss::HW_EXPONENT` | const | no | no | - | - | no |
| `headloss::hazen_williams_resistance` | fn | yes | yes | yes | no | yes |
| `headloss::hazen_williams_loss` | fn | yes | yes | yes | no | yes |
| `inp::FlowUnits` | type | yes | no | - | - | yes |
| `inp::HeadlossFormula` | type | no | no | - | - | no |
| `inp::InpCounts` | type | no | no | - | - | no |
| `inp::InpCounts.junctions` | field | no | no | - | - | yes |
| `inp::InpCounts.reservoirs` | field | no | no | - | - | yes |
| `inp::InpCounts.tanks` | field | no | no | - | - | yes |
| `inp::InpCounts.pipes` | field | no | no | - | - | yes |
| `inp::InpOptions` | type | no | no | - | - | no |
| `inp::InpOptions.units` | field | yes | no | - | - | yes |
| `inp::InpOptions.headloss` | field | no | no | - | - | no |
| `inp::InpTables` | type | yes | no | - | - | yes |
| `inp::InpTables.junction_ids` | field | no | no | - | - | yes |
| `inp::InpTables.junctions` | field | no | no | - | - | yes |
| `inp::InpTables.reservoir_ids` | field | no | no | - | - | yes |
| `inp::InpTables.reservoirs` | field | no | no | - | - | yes |
| `inp::InpTables.tank_ids` | field | no | no | - | - | yes |
| `inp::InpTables.tanks` | field | no | no | - | - | yes |
| `inp::InpTables.pipe_ids` | field | no | no | - | - | yes |
| `inp::InpTables.pipes` | field | no | no | - | - | yes |
| `inp::inp_counts` | fn | no | no | yes | no | yes |
| `inp::inp_read` | fn | yes | yes | yes | no | yes |
| `inp::flow_unit_factor` | fn | yes | yes | yes | no | yes |
| `law::Law` | type | no | no | - | - | yes |
| `law::pipe_loss` | fn | yes | yes | yes | no | yes |
| `lib::VERSION` | const | no | no | - | - | no |
| `linalg::PIVOT_ULPS` | const | yes | no | - | - | no |
| `linalg::ldlt_solve` | fn | yes | yes | yes | no | yes |
| `manning::manning_loss` | fn | yes | yes | yes | no | yes |
| `minor::minor_loss` | fn | yes | yes | yes | no | yes |
| `model::GRAVITY` | const | yes | no | - | - | no |
| `model::Junction` | type | no | no | - | - | yes |
| `model::Junction.elevation` | field | yes | no | - | - | yes |
| `model::Junction.demand` | field | yes | yes | - | - | yes |
| `model::FixedHead` | type | no | no | - | - | yes |
| `model::FixedHead.head` | field | yes | no | - | - | yes |
| `model::Pipe` | type | no | yes | - | - | yes |
| `model::Pipe.start` | field | no | no | - | - | yes |
| `model::Pipe.end` | field | no | no | - | - | yes |
| `model::Pipe.length` | field | yes | yes | - | - | yes |
| `model::Pipe.diameter` | field | yes | yes | - | - | yes |
| `model::Pipe.roughness` | field | yes | yes | - | - | yes |
| `model::Pipe.minor_loss` | field | no | yes | - | - | yes |
| `model::Pipe.open` | field | no | no | - | - | yes |
| `model::Tank` | type | no | no | - | - | yes |
| `model::Tank.elevation` | field | yes | no | - | - | yes |
| `model::Tank.init_level` | field | yes | no | - | - | yes |
| `model::Tank.min_level` | field | yes | no | - | - | yes |
| `model::Tank.max_level` | field | yes | no | - | - | yes |
| `model::Tank.diameter` | field | yes | yes | - | - | yes |
| `model::Tank::check` | method | no | yes | yes | no | yes |
| `model::Network` | type | no | no | - | - | yes |
| `model::Network.junctions` | field | no | no | - | - | yes |
| `model::Network.fixed` | field | no | no | - | - | yes |
| `model::Network.pipes` | field | no | no | - | - | yes |
| `model::Network::nodes` | method | yes | no | no | no | yes |
| `model::Network::check` | method | yes | yes | yes | no | yes |
| `model::Options` | type | no | no | - | - | yes |
| `model::Options.tolerance` | field | no | yes | - | - | yes |
| `model::Options.max_iterations` | field | no | yes | - | - | yes |
| `model::Options::standard` | method | yes | yes | no | no | yes |
| `model::Options::check` | method | yes | yes | yes | no | yes |
| `model::Stats` | type | no | no | - | - | no |
| `model::Stats.iterations` | field | no | no | - | - | yes |
| `model::Stats.change` | field | no | no | - | - | no |
| `model::work_len` | fn | yes | no | no | no | yes |
| `model::check_slices` | fn | yes | no | yes | no | yes |
| `pump::pump_curve_one_point` | fn | yes | yes | yes | no | yes |
| `pump::pump_curve_three_points` | fn | yes | yes | yes | no | yes |
| `pump::pump_gain` | fn | yes | yes | yes | no | yes |
| `pump::pump_flow_at_head` | fn | no | yes | yes | no | yes |
| `tank::tank_area` | fn | yes | yes | yes | no | yes |
| `tank::tank_volume` | fn | yes | yes | yes | no | yes |
| `tank::tank_step` | fn | no | yes | yes | no | yes |
| `tank::pattern_factor` | fn | yes | yes | yes | no | yes |
| `tank::curve_tank_volume` | fn | no | yes | yes | no | yes |
| `tank::curve_tank_level` | fn | no | yes | yes | no | yes |
| `tank::tank_fill_time` | fn | no | yes | yes | no | yes |
| `tank::curve_tank_fill_time` | fn | no | yes | yes | no | yes |
| `tank::curve_tank_step` | fn | no | yes | yes | no | yes |

- Missing units (71 of 114): darcy::darcy_friction_factor, darcy::colebrook_friction_factor, darcy::churchill_friction_factor, darcy::haaland_friction_factor, eps::EpsModel.junctions, eps::EpsModel.reservoirs, eps::EpsModel.tanks, eps::EpsModel.pipes, eps::EpsModel.law, eps::EpsModel.pattern, eps::EpsModel.pattern_step, eps::EpsModel.hydraulic_step, eps::EpsModel.steps, eps::EpsBuffers, eps::EpsBuffers.work, eps::EpsBuffers.junctions, eps::EpsBuffers.fixed, eps::EpsResults, eps::EpsResults.heads, eps::EpsResults.flows, eps::EpsResults.levels, eps::eps_run, error::Error, float::Float, headloss::HW_RADIUS_EXPONENT, headloss::HW_EXPONENT, inp::HeadlossFormula, inp::InpCounts, inp::InpCounts.junctions, inp::InpCounts.reservoirs, inp::InpCounts.tanks, inp::InpCounts.pipes, inp::InpOptions, inp::InpOptions.headloss, inp::InpTables.junction_ids, inp::InpTables.junctions, inp::InpTables.reservoir_ids, inp::InpTables.reservoirs, inp::InpTables.tank_ids, inp::InpTables.tanks, inp::InpTables.pipe_ids, inp::InpTables.pipes, inp::inp_counts, law::Law, lib::VERSION, model::Junction, model::FixedHead, model::Pipe, model::Pipe.start, model::Pipe.end, model::Pipe.minor_loss, model::Pipe.open, model::Tank, model::Tank::check, model::Network, model::Network.junctions, model::Network.fixed, model::Network.pipes, model::Options, model::Options.tolerance, model::Options.max_iterations, model::Stats, model::Stats.iterations, model::Stats.change, pump::pump_flow_at_head, tank::tank_step, tank::curve_tank_volume, tank::curve_tank_level, tank::tank_fill_time, tank::curve_tank_fill_time, tank::curve_tank_step.
- Missing range (69 of 114): eps::EpsModel, eps::EpsModel.junctions, eps::EpsModel.reservoirs, eps::EpsModel.tanks, eps::EpsModel.pipes, eps::EpsModel.law, eps::EpsModel.pattern, eps::EpsModel.pattern_step, eps::EpsModel.hydraulic_step, eps::EpsModel.steps, eps::EpsBuffers, eps::EpsBuffers.junctions, eps::EpsBuffers.fixed, eps::EpsResults, eps::EpsResults.heads, eps::EpsResults.flows, eps::EpsResults.levels, error::Error, float::Float, headloss::HW_K_SI, headloss::HW_RADIUS_EXPONENT, headloss::HW_EXPONENT, inp::FlowUnits, inp::HeadlossFormula, inp::InpCounts, inp::InpCounts.junctions, inp::InpCounts.reservoirs, inp::InpCounts.tanks, inp::InpCounts.pipes, inp::InpOptions, inp::InpOptions.units, inp::InpOptions.headloss, inp::InpTables, inp::InpTables.junction_ids, inp::InpTables.junctions, inp::InpTables.reservoir_ids, inp::InpTables.reservoirs, inp::InpTables.tank_ids, inp::InpTables.tanks, inp::InpTables.pipe_ids, inp::InpTables.pipes, inp::inp_counts, law::Law, lib::VERSION, linalg::PIVOT_ULPS, model::GRAVITY, model::Junction, model::Junction.elevation, model::FixedHead, model::FixedHead.head, model::Pipe.start, model::Pipe.end, model::Pipe.open, model::Tank, model::Tank.elevation, model::Tank.init_level, model::Tank.min_level, model::Tank.max_level, model::Network, model::Network.junctions, model::Network.fixed, model::Network.pipes, model::Network::nodes, model::Options, model::Stats, model::Stats.iterations, model::Stats.change, model::work_len, model::check_slices.
- Missing Errors section (3 of 114): model::Network::nodes, model::Options::standard, model::work_len.
- Missing precision statement (39 of 114): darcy::reynolds, darcy::darcy_friction_factor, darcy::darcy_weisbach_loss, darcy::colebrook_friction_factor, darcy::churchill_friction_factor, darcy::haaland_friction_factor, demand::emitter_flow, demand::pressure_demand, eps::eps_run, gga::gga_solve, headloss::hazen_williams_resistance, headloss::hazen_williams_loss, inp::inp_counts, inp::inp_read, inp::flow_unit_factor, law::pipe_loss, linalg::ldlt_solve, manning::manning_loss, minor::minor_loss, model::Tank::check, model::Network::nodes, model::Network::check, model::Options::standard, model::Options::check, model::work_len, model::check_slices, pump::pump_curve_one_point, pump::pump_curve_three_points, pump::pump_gain, pump::pump_flow_at_head, tank::tank_area, tank::tank_volume, tank::tank_step, tank::pattern_factor, tank::curve_tank_volume, tank::curve_tank_level, tank::tank_fill_time, tank::curve_tank_fill_time, tank::curve_tank_step.
- Missing compiling example (14 of 114): error::Error, float::Float, headloss::HW_K_SI, headloss::HW_RADIUS_EXPONENT, headloss::HW_EXPONENT, inp::HeadlossFormula, inp::InpCounts, inp::InpOptions, inp::InpOptions.headloss, lib::VERSION, linalg::PIVOT_ULPS, model::GRAVITY, model::Stats, model::Stats.change.
- `capi/examples/example.c` calls the public functions: hazen_williams_loss, reynolds, emitter_flow, pump_curve_one_point; binding-only calls: error_kind, error_kind_name.
- `wasm/js/example.mjs` calls the public functions: hazen_williams_loss, reynolds, emitter_flow, pump_curve_one_point; binding-only calls: none.
- Public functions with no C or Node example call (30 of 34): darcy_friction_factor, darcy_weisbach_loss, colebrook_friction_factor, churchill_friction_factor, haaland_friction_factor, pressure_demand, eps_run, gga_solve, hazen_williams_resistance, inp_counts, inp_read, flow_unit_factor, pipe_loss, ldlt_solve, manning_loss, minor_loss, work_len, check_slices, pump_curve_three_points, pump_gain, pump_flow_at_head, tank_area, tank_volume, tank_step, pattern_factor, curve_tank_volume, curve_tank_level, tank_fill_time, curve_tank_fill_time, curve_tank_step.

Both examples also call the f32 form of `reynolds` (`rm_fluidnetwork_reynolds_f32`, `m.f32.reynolds`).

## Recheck commands and route availability

- `cargo test --offline --locked -j 2 --test sverif`: baseline 12 passed, zero failed/ignored, 0.02 s. After adding recheck_report_and_followups_are_consistent: 13 passed, zero failed/ignored, 0.02 s. The added test first failed on the old report, whose grade was not the last line. The no-default-features focused run also passes all 13 tests (0.19 s).
- System isolated Python cannot import mpmath. The supplied isolated oracle environment imports mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1; importing fluids raises ModuleNotFoundError. No package was downloaded.
- With that interpreter, `python -I tools/sverif/fresh_points.py --out target/sverif-fresh-points.tsv` exits 0; `cmp target/sverif-fresh-points.tsv tests/sverif/generated/fresh_points.tsv` exits 0. All 31 functions retain six fresh calls in both types.
- Fresh fluids X is SKIPPED: command `python3 -I tools/sverif/fresh_points.py` records `ModuleNotFoundError: No module named 'fluids'` in the `#ROUTE fluids UNAVAILABLE` row of tests/sverif/generated/fresh_points.tsv. No other route is counted as a fluids call; test route_x_fluids_is_recorded_and_never_replaced checks this.
- Fresh route X (numpy/scipy, float64, not fluids): `scipy.optimize.brentq` solves the inverse pump curve for six calls; test route_x_numpy_scipy_inverse_pump_agrees compares the crate within relative 1e-9. Package versions (from the tsv header): numpy 2.3.5, scipy 1.16.3, mpmath 1.3.0, python 3.14.4.
- Fresh independent S roots: `scipy.optimize.root` (hybr) on node-head continuity with per-pipe `brentq` inverse losses solves six gga_solve and six eps_run calls (EPS node-head roots per step plus explicit Euler of the tank); test route_s_scipy_network_and_eps_roots_agree compares heads, flows and levels within 1e-7 of the output-class maximum.
- D2.24 resolved: `#SIZE` rows hold exact Python integers of junctions*(junctions+1)+2*pipes. Test work_len_matches_checked_integer_sizes_and_overflow_stays_outside compares work_len with a checked usize expression for representable sizes, and checks that the rows past usize::MAX are overflow counts. work_len keeps its documented unchecked formula: counts that overflow usize are outside its domain, no overflow return is promised, and work_len is not called on them.
- Upstream public API inventory remains SKIPPED under the provenance restrictions. `cargo public-api --version` exits 101 (no such command); `cargo llvm-cov --version` prints cargo-llvm-cov 0.9.1. Coverage collection remains SKIPPED: it does not replace the missing mathematical route evidence.
- Binding replay results refer to the core as the ABI reference; this does not count as an independent hydraulic oracle. Python binding tests are outside the declared gate and were not run.



Required gate command (run from the repository root):

```sh
mkdir -p target/sverif-tmp target/sverif-cache
TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh
```

Exit: 1. Relevant output: `test_pkg();` followed by `!!!!! test failed` and
`Package output must be outside the repository`. The command never prints GATE GREEN.
Earlier checks passed: fixtures/specs/docs/lints, Rust workspace and no_std tests,
41 doctests, microcontroller build, Go race tests and cross builds, C smoke (1177 checks),
wasm equal-bit replay (3196 rows), and Perl (4353 tests). No protected gate or MATLAB file was changed.

Scalar S retry (fix R3-5): the check of the command below is now a test. `tools/sverif/fresh_points.py`
writes one `#S` row per fresh scalar call (16 functions, 96 calls): the f32 inputs, fresh O and route S,
50 significant digits each, both evaluated at 100 digits. `tests/sverif.rs`
`fresh_route_s_agrees_with_fresh_o_for_scalar_functions` compares them exactly in decimal against
1e-40 * max(abs(o), 1e-100), checks that the O cells match the 17-digit fresh O of the same inputs, and
runs in under 5 seconds (0.05 s for the whole file). `decimal_scale_rule_is_exact` checks the comparison
itself. Regenerating the tsv left every earlier row unchanged.

The recheck 3 command below is kept as the record. It includes the independent three-point exponent root
and tank area/volume quadrature. It excludes gga_solve_s, whose signature differs; network S is the
scipy root route.

```python
import sys
from pathlib import Path
sys.path[:0] = [str(Path(p).resolve()) for p in ("tools/oracle", "tools/sverif")]
import formulas as fo
import fresh_points as fresh
import mpmath as mp
counts = {}
with mp.workdps(100):
    for line in Path("tests/sverif/generated/fresh_points.tsv").read_text().splitlines():
        if line.startswith("#"):
            continue
        name, _, raw, _, _ = line.split("\t")
        route = getattr(fo, name + "_s", None)
        if route is None or name == "gga_solve":
            continue
        a = tuple(float(v) for v in raw.split(","))
        o = fresh.fresh_oracle(name, a, fo, mp)
        s = (route(list(a[1:int(a[0])+1]), a[-2], a[-1])
             if name == "pattern_factor" else route(*a))
        oo, ss = [v if isinstance(v, list) else [v] for v in (o, s)]
        assert len(oo) == len(ss)
        for x, y in zip(oo, ss):
            assert abs(x-y) <= mp.mpf("1e-40") * max(abs(x), mp.mpf("1e-100"))
        counts[name] = counts.get(name, 0) + 1
assert len(counts) == 16 and set(counts.values()) == {6}
print("O/S: 16 functions, 96 fresh calls, relative difference <= 1e-40")
```

## Recheck 2: wrapper error surfaces (wasm and Python)

- wasm: `wasm/tests/replay.mjs` now checks `FluidNetworkError` in both precisions. Reachable core errors (`emitter_flow`, `reynolds`, `hazen_williams_loss`) give status 257 or 513, code `invalid_input` and the named input and reason. An unknown function name gives status 100 (`BAD_CALL`), code `bad_call`, input `name`, reason `unknown function`. The panic, unknown-error and null-pointer statuses (7, 8, 6) cannot be raised through the module; the test checks only that they are distinct from `BAD_CALL` and from each other. It does not claim a runtime test of them. Command: `node wasm/tests/replay.mjs target/wasm/fixture_results.tsv`; result: 3196 fixture rows with equal bits, all error checks pass.
- Python: the declared route is `python/tests/test_replay.py`, which lists all 34 functions in both precisions. It needs `RICEMATH_FLUID_NETWORK_RESULTS` (the native fixture results) and the capi library built with `cargo build --release -p ricemath-fluid-network-capi`. The library built. The command `python3 -m pytest python/tests/test_replay.py -q -p no:cacheprovider` without the results variable gave 1 passed and 3 failed (the three failures are the assertion that the variable is set). With the variable set to `target/wasm/fixture_results.tsv`, this session's sandbox refused to run the command, so the replay of 34 functions and the eight exception mappings was NOT executed. Runtime blocker: environment variables cannot be set in this session. Python replay and exception-mapping coverage stayed SKIPPED in recheck 2. Recheck 3 (R3-3) ran them; see below. No dependency or pytest suite was added.

Grade: B. Core: B; C: B; wasm: B; Go: B; Python: B (runtime checks SKIPPED).
Perl passed its 4353 tests. MATLAB replay compared 2826 bound rows without differences, but its packaging test failed. Excel and XLL are SKIPPED in this run because the gate stopped first; this recheck does not extend the D5 inventory to those surfaces.


Edge coverage (FNET-SVERIF-FIX-R2-2): `tests/sverif.rs` now has explicit tests for per-function result overflow, one-sided knot slopes, exponent-one zero-flow slope, Colebrook endpoint domains, near-equal-head fits, curve-before-query errors, topology validation and reader lexical cases, in both float types. No numerical defect was found, so no ignored test was added.

## Recheck 3

- `cargo test --offline --test sverif`: 28 passed, 0 failed, 0 ignored (0.05 s). No test was ignored before
  this row, so no ignore attribute was removed.
- Python retry: `cargo build --offline --release -p ricemath-fluid-network-capi` and the wasm
  `fixture_results` example ran; the pytest command with the two environment variables was refused by the
  sandbox of this session. D5.15 and D5.16 stay SKIPPED with that reason.
- D1.10 stays SKIPPED: the provenance rule forbids reading the solver sources.
- R3-4: the per-item crosswalk (section above) is checked by two new tests in `tests/sverif.rs`; no
  ignored test exists, so none was turned on. src/ docs were not changed.
- Grade by crate: core B (D6, D7.3); C B (D5.1; D5.3 and D5.4 closed by the recheck 3 fix); wasm B (D5.9); Go B (D5.17);
  Python B (D5.15, D5.16 SKIPPED). R3-3 below executes the Python runtime checks and closes D5.15 and D5.16.
- Fix R3-2 (2026-12-07): D5.9 is closed (yes): the wasm Node witnesses of each reachable core kind are in
  wasm/tests/replay.mjs; wasm grade A. The grade line above is the record of recheck 3.

## Recheck 3: Python runtime replay (FNET-SVERIF-FIX-R3-3)

Build: `cargo build --offline --locked --release -p ricemath-fluid-network-capi` and
`cargo run --offline --locked --quiet -p ricemath-fluid-network-wasm --example fixture_results > target/wasm/fixture_results.tsv`
(3196 rows, last line `END 3196`).

Replay command: `env RICEMATH_FLUID_NETWORK_LIB=$PWD/target/release/libricemath_fluid_network_capi.so RICEMATH_FLUID_NETWORK_RESULTS=$PWD/target/wasm/fixture_results.tsv python3 -m pytest python/tests/test_replay.py -v -p no:cacheprovider`

Output: `test_fixture_rows_replay PASSED`, `test_every_function_covered PASSED`,
`test_missing_results_fails PASSED`, `test_invalid_reference_protocol PASSED`; `4 passed in 2.15s`
(Python 3.14.4, pytest 9.0.2).

Pass count per function: a script outside the repository, run with the same two variables, called
`compare_row` of `python/tests/test_replay.py` on each row and counted the empty results.

| Precision | Functions | Functions with all rows passed | Rows passed |
|---|---|---|---|
| f64 | 34 | 34 | 1598 / 1598 |
| f32 | 34 | 34 | 1598 / 1598 |

Rows per function (equal in f64 and f32): emitter_flow 111, pressure_demand 149, reynolds 56,
darcy_friction_factor 92, darcy_weisbach_loss 71, colebrook_friction_factor 24, churchill_friction_factor 26,
haaland_friction_factor 14, hazen_williams_resistance 9, hazen_williams_loss 130, work_len 1, check_slices 1,
ldlt_solve 1, gga_solve 59, inp_counts 29, inp_read 60, flow_unit_factor 11, manning_loss 52, minor_loss 123,
pipe_loss 63, pump_curve_one_point 38, pump_curve_three_points 18, pump_gain 97, pump_flow_at_head 42,
tank_area 8, tank_volume 9, tank_step 122, pattern_factor 29, curve_tank_volume 18, curve_tank_level 12,
tank_fill_time 12, curve_tank_fill_time 8, curve_tank_step 7, eps_run 96.

Error rows that crossed ctypes in the replay with equal status and detail (f64, f32): kind 1 invalid_input
(90, 90), kind 2 singular (1, 1), kind 4 no_value (6, 7), kind 5 parse (7, 7). The fixtures have no row
of kinds 3, 6, 7 or 8.

Exception mappings: the same script called `ricemath_fluid_network._errors.check(code, detail)` with a
zeroed `FluidnetworkErrorDetail` for each kind, with code = kind and code = kind + 3 * 256. For each it
checked the class (the one exported by the package), the base class, `kind`, `kind_name` (from the C
library), `status` and `position` (None, then 2).

| Kind | Exception | Base | Kind name | Result |
|---|---|---|---|---|
| 1 | InvalidInputError | ValueError | invalid_input | passed |
| 2 | SingularError | ArithmeticError | singular | passed |
| 3 | NoConvergenceError | ArithmeticError | no_convergence | passed |
| 4 | NoValueError | ArithmeticError | no_value | passed |
| 5 | ParseError | ValueError | parse | passed |
| 6 | NullPointerError | ValueError | null_pointer | passed |
| 7 | PanicError | RuntimeError | panic | passed |
| 8 | UnknownErrorError | RuntimeError | unknown | passed |

Kinds 3, 6, 7 and 8 are checked through the mapping only; no public Python call raised them from the
library in this check. Missing library: `env RICEMATH_FLUID_NETWORK_LIB=/nonexistent/lib.so python3 -c
"import ricemath_fluid_network"` (with `python` on the path) raised LibraryNotFoundError, a subclass of
OSError, whose message names the variable. D5.15 and D5.16 are yes. No dependency, no pytest suite and
no ignored test was added or changed.

## Recheck 4

Base commit: f52eeddaf59a63e385d00aef968a185de9d11a05 (all five R3 fix rows merged).

- `cargo test --offline --test sverif`: 33 passed, 0 failed, 0 ignored. No test was ignored before this
  row, so no ignore attribute was removed. The follow-up check now expects KEY_TAIL `SVERIF-FIX-R4-<n>-`.
- Closed since recheck 3 (yes): D5.3, D5.4 (R3-1 C witnesses), D5.9 (R3-2 Node witnesses), D5.15, D5.16
  (R3-3 Python runtime replay), D7.3 (R3-5 generated S rows, test
  fresh_route_s_agrees_with_fresh_o_for_scalar_functions passes).
- D1.10 retry: PROVENANCE.md still classifies the solver sources as not read and no permitted upstream
  documentation is in the repository; the statement forbids reading solver code. SKIPPED with that reason.
  No follow-up row can close it: it needs permitted upstream documentation from the owner.
- D5.1 open: the merged capi/tests/replay.rs replays 21 functions; 6 more are replayed by
  capi/tests/smoke.c; inp_counts, inp_read, gga_solve and eps_run have no C fixture replay (EXCLUDED).
  The recheck 3 text that named a `data_table()` replay did not match the merged file and is corrected.
- D5.17 open: go/replay_test.go `errorMatches` has no NoConvergence branch, and the four C exclusions of
  D5.1 have no C replay.
- D6.1, D6.3, D6.4 open: the R3-4 crosswalk tests pass and list the gaps (71 items without units, 69
  without a range, 3 without an Errors section, no precision statement in any of the 39 functions and
  methods, 14 types, fields and constants without a doctest). The docs in src/ are unchanged, so the gaps
  remain. Closing them needs a docs change in src/, which a later row must allow.
- No check showed wrong code; no numerical defect was found and no code was fixed.
- Grade by crate: core B (D1.10, D6.1, D6.3, D6.4); C B (D5.1); wasm A; Go B (D5.17); Python A.


## Recheck 5

Base commit: dd69f3dcd445822fec1487e9ebea4a14310b664f. Since the last grade (2026-12-07, f52eeddaf59a63e385d00aef968a185de9d11a05) src/ grew from 37 to 118 distinct public function names (the TSV and the definitions count 81 added names; `git grep` of `pub fn` names, sorted, compared). The definitions of the 81 added names were written first (docs/sverif/dod.md, section "Scope added since 2026-12-07", 55 statements D1.14 to D7.10, from signatures, doc summaries, spec/ and PLAN.md only). Fresh points: 80 rows (`#N` rows) for 8 families, 10 points each, drawn by tools/sverif/fresh_points.py, expected values from mpmath 1.4.1 at 50 digits (run with `python -I`), rounded to f32 before evaluation, none in tests/fixtures/ or tests/data/. Bound: 256 (eps scale + tiny), scale |o| (and the larger concentration input for tank_cmix_step).

Time was short: the families with the most used functions were finished first. Not checked in this row: the `_u` and `_propagate` forms (all modules), controls, inp_sections, eps_run_curve_*, curve_tank_event_time_lin, sparse_pcg_solve, force_scalar_kernel and the binding inventory of the added names. Their statements are SKIPPED with the reason "not checked in this row".

Old statements: a statement that was yes with a test or the gate as evidence is rerun by `cargo test --offline --test sverif` at the head (all not ignored tests pass); a yes with document or inspection evidence only is SKIPPED (not read again); partial rows of recheck 4 are `no` (F1 open); D1.10 stays SKIPPED.

Findings of recheck 5:

F3 (grade C, repaired): tank_cmix_step loses digits when the net flow is far below the inflow (net / inflow below 1e-4): the result uses `(volume/end)^(inflow/net)`, which amplifies the rounding of the end volume by inflow/net. Input (f32 values): volume 54.368446350097656, conc 1.0741833448410034, c_in 2.682156801223755, inflow 0.10990021377801895, outflow 0.10989946871995926, dt 175.2897186279297. Expected 1.5539325027874684; found 1.5539325027802684 in f64 and 1.5509402751922607 in f32. Two more points fail the same way (see the ignored tests). Ignored tests: tank_cmix_step_near_zero_net_flow_f64, tank_cmix_step_near_zero_net_flow_f32. Repaired: tank_cmix_step now computes exp(-(inflow dt / volume) ln(1+x)/x) with x = net dt / volume and ln_1p, so no division by net remains. Tests: `tank_cmix_step_near_zero_net_flow_f64`, `tank_cmix_step_near_zero_net_flow_f32`, `tank_cmix_step_net_zero_and_tiny_net_agree`.

F4 (grade B, open): the checks listed above as SKIPPED "not checked in this row" are missing. This is a missing-check finding; no value is wrong.

F1 (grade B, open) stays as in recheck 4 (D1.10, D5.1, D5.17, D6.1, D6.3, D6.4).

Counts: 115 yes, 6 no, 40 SKIPPED over 106 old and 55 new statements.

| Id | Status | Evidence or reason |
|---|---|---|
| D1.1 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs compiles both Float types and model/result structures; src/model.rs and src/error.rs declarati... |
| D1.2 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: src/linalg.rs unit tests exercise LDLT in both types; model checks and tests/sverif.rs compile the promised ca... |
| D1.3 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs oracle_call compiles the seven spec interfaces for both types; all fresh_points_both_types cal... |
| D1.4 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs oracle_call compiles pump/demand interfaces for both types; fresh replay passes.... |
| D1.5 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs oracle_call compiles tank/pattern interfaces for both types; fresh replay passes.... |
| D1.6 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs solve_network/solve_eps compile Law, GGA and EPS caller buffers for both types; fresh replay p... |
| D1.7 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/inp.rs replay_f64/f32 and exact_unit_definitions exercise the public reader types and functions; workspa... |
| D1.8 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs imports later friction/pump functions through their modules; all both-type calls compile and r... |
| D1.9 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs imports all five tank additions through tank; both-type calls compile and replay.... |
| D1.10 | SKIPPED | reason of recheck 4 stays: F1 remains open: PROVENANCE.md classifies solver sources as not read; no permitted upstream inventory is avail... |
| D1.11 | SKIPPED | not checked in this row (document or inspection evidence of recheck 4 was not read again) |
| D1.12 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: grep of todo!/unimplemented!/panic! in src/ found none; tools/check_specs.py ran (see gate); public-function d... |
| D1.13 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Cargo.toml has libm only; src/lib.rs forbids unsafe and selects no_std; gate checks std/no_std, clippy and the... |
| D2.1 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs fresh_points_both_types: hazen_williams_resistance and loss, 6 and 12 values vs route O... |
| D2.2 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs fresh_points_both_types: reynolds, 6 points vs route O... |
| D2.3 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs fresh_points_both_types: darcy_friction_factor, 6 points at both knots and main range... |
| D2.4 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs fresh_points_both_types: darcy_weisbach_loss loss and slope, 12 values... |
| D2.5 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: Colebrook: six calls, factor by 60-digit implicit root and slope by mpmath.diff; fresh_points... |
| D2.6 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: Churchill and Haaland: six calls each against their own 60-digit defining expressions; fresh_... |
| D2.7 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs fresh_points_both_types: manning_loss loss and slope, 12 values... |
| D2.8 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs fresh_points_both_types: minor_loss loss and slope, 12 values... |
| D2.9 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs fresh_points_both_types: pump_curve_one_point, 18 values... |
| D2.10 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: Three-point fit: six calls including three near-equal flow pairs; all coefficients replayed a... |
| D2.11 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: Gain and slope: six curves/speeds with c below, equal to and above one; zero-flow finite-slop... |
| D2.12 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: Inverse flow and slope: six fresh calls at heads below shutoff, including zero head and near-... |
| D2.13 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: pressure_demand: six fresh calls below, at and inside pressure branches; emitter_flow retains... |
| D2.14 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: tank_area, tank_volume, tank_step: six calls each; area, volume, interior steps and both clam... |
| D2.15 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: pattern_factor: six fresh factor/time calls including nonbinary step and long time; independe... |
| D2.16 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: curve_tank_volume and curve_tank_level: six fresh monotone curves each, including knots and f... |
| D2.17 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: tank_fill_time, curve_tank_fill_time and curve_tank_step: six calls each, signed inflows, dir... |
| D2.18 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: pipe_loss: six signed-flow calls covering every Law with positive minor coefficients; both ou... |
| D2.19 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: gga_solve: six fresh two-junction loop networks, all heads and flows replayed against the 60-... |
| D2.20 | SKIPPED | not checked in this row (document or inspection evidence of recheck 4 was not read again) |
| D2.21 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: eps_run: six fresh reservoir/tank/junction models, three hydraulic steps with changing demand... |
| D2.22 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: inp_counts and inp_read: six fresh ASCII texts encoded in TSV, all six supported sections; ev... |
| D2.23 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/inp.rs: flow_unit_factor: fixture replay checks all ten fixed unit variants against the exact-definition... |
| D2.24 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. work_len_matches_checked... |
| D3.1 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: every_nonfinite_argument_f64/f32 checks each scalar and nested float field; eps_properties_bo... |
| D3.2 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: finite_edge_matrix_both_types: each argument alone at signed zero, -1, signed smallest subnor... |
| D3.3 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: first_invalid_argument_across_the_matrix; tests/law.rs: invalid_inputs_and_check_order.... |
| D3.4 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. per_function_result_over... |
| D3.5 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: representable_loss_survives_resistance_overflow: independent velocity-form loss for a tiny pi... |
| D3.6 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. one_sided_knot_slopes_an... |
| D3.7 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. colebrook_endpoint_domai... |
| D3.8 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: finite_edge_matrix_both_types; tests/friction_explicit.rs: replay_and_properties_f64/f32 chec... |
| D3.9 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: finite_edge_matrix_both_types; fresh_loss_properties_both_types: zero K, positive-only parame... |
| D3.10 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. near_equal_head_fits (R2... |
| D3.11 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. one_sided_knot_slopes_an... |
| D3.12 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/pump_inverse.rs: fixture_rows_f64/f32 checks shutoff errors; tests/sverif.rs matrices validate inverse p... |
| D3.13 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/demand.rs: demand_is_continuous_at_both_limits and emitter_flow_and_slope_are_zero_at_and_below_zero; ex... |
| D3.14 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks inward/outward and crossing steps at both... |
| D3.15 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks period repetition; tests/tank.rs replays ... |
| D3.16 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. curve_errors_come_before... |
| D3.17 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: finite_edge_matrix_both_types covers zero inflow and fresh_storage_and_pump_properties_both_t... |
| D3.18 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/gga.rs: errors_and_slice_names checks the closed-pipe island and fixture_networks_conserve_flow_and_head... |
| D3.19 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. topology_validation_name... |
| D3.20 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/gga.rs: errors_and_slice_names checks NoConvergence { iterations: 1 } and callback error propagation.... |
| D3.21 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: eps_properties_both_types checks full tank clamping with continuing flow and rejects invalid ... |
| D3.22 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. reader_lexical_and_error... |
| D3.23 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs matrices and representable_loss_survives_resistance_overflow cover InvalidInput/NoValue; tests... |
| D4.1 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: fresh_loss_properties_both_types: signed sweep for all four loss laws; bitwise oddness and nu... |
| D4.2 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: fresh_loss_properties_both_types: length scaling, resistance form, n*h/q slope, diameter and ... |
| D4.3 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/darcy.rs: laminar_loss_linear_in_flow and turbulent_friction_monotonic use independent caller inputs.... |
| D4.4 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/colebrook.rs: close_to_swamee_jain_and_falling and slope_matches_central_difference exercise fresh f64 i... |
| D4.5 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/friction_explicit.rs: replay_and_properties_f64/f32 checks fresh low-Re Churchill and roughness sweeps.... |
| D4.6 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: fresh_loss_properties_both_types: Manning quadratic scaling, minor K scaling, 2*h/q slopes an... |
| D4.7 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks fitted three-point values, falling gain a... |
| D4.8 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/pump_inverse.rs: inverse_properties_f64/f32 checks independently authored inputs for inverse round trips... |
| D4.9 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/demand.rs: demand_rises_with_pressure_and_stays_in_range, demand_is_continuous_at_both_limits and emitte... |
| D4.10 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: fresh_storage_and_pump_properties_both_types: independent volume balance, zero inflow and pat... |
| D4.11 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks monotonic volumes and inverse round trips... |
| D4.12 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: fresh_storage_and_pump_properties_both_types: equivalent constant-area curves give matching s... |
| D4.13 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/law.rs: zero_minor_loss_is_the_major_law and positive_minor_loss_is_the_sum_of_parts check fresh f64 inp... |
| D4.14 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: call_network and eps_properties_both_types use solve, which checks independent continuity and... |
| D4.15 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/sverif.rs: eps_properties_both_types checks step zero against a separate solve and signed volume balance... |
| D4.16 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: tests/inp.rs: replay_f64/f32 also runs round_trip on independently authored TEXT, including values, units and ... |
| D5.1 | no | F1 stays open: F1, recheck 4 (merged base): capi/tests/replay.rs replays 21 functions in f64 and f32 against the core, error ... |
| D5.2 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: capi/tests/mutants_1_fault_of.rs every_kind_name_keeps_its_numeric_kind_with_position_bits checks kinds 0-8 an... |
| D5.3 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: F1, recheck 3 fix: capi/tests/mutants_1_fault_of.rs checks Singular, Parse, zeroed success detail and null det... |
| D5.4 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: F1, recheck 3 fix: capi/tests/mutants_1_fault_of.rs checks sentinels and zeroed detail for gain/pipe, law, ldl... |
| D5.5 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: wasm workspace given_catalogue_when_checked_then_matches_c_exports and both given_all_functions_when_called_th... |
| D5.6 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: wasm both-precision all-functions Rust tests pass; Node replay compares native core bits for every fixture fun... |
| D5.7 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: wasm all-functions tests and Node replay include structural functions and both precisions; check-types.mjs com... |
| D5.8 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: wasm both-precision all-functions tests and Node replay cover the remaining catalogue; fixture stream requires... |
| D5.9 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: F1, fix R3-2: wasm/tests/replay.mjs checks FluidNetworkError (status, code, input, reason, message) in f64 and... |
| D5.10 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Go headloss replay test covers the eleven numerical functions in both precisions; gate go test -race exercises... |
| D5.11 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Go demand_test.go, pump_test.go and tank_test.go replays cover both precisions; gate go test -race exercises t... |
| D5.12 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Go model/linalg/gga/eps/inp tests exercise structural APIs and both-type fixture replays; gate go test -race e... |
| D5.13 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Go model_test.go checks nodes, validation and defaults; inp_part5_test.go checks law dispatch; gate go test -r... |
| D5.14 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: Go TestErrors checks every typed error field, text, errors.Is and errors.As; solver/parser tests exercise retu... |
| D5.15 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: F1, recheck 3 (R3-3): python/tests/test_replay.py ran with both environment variables set (command in "Recheck... |
| D5.16 | SKIPPED | not checked in this row (document or inspection evidence of recheck 4 was not read again) |
| D5.17 | no | F1 stays open: F1, recheck 3: C exclusions are listed with reasons, wasm and Go inventories are recorded below; the Python ru... |
| D6.1 | no | F1 stays open: F1, recheck 3: public_item_inventory_matches_report (R2-5) passes. It records model::work_len without an Error... |
| D6.2 | SKIPPED | not checked in this row (document or inspection evidence of recheck 4 was not read again) |
| D6.3 | no | F1 stays open: F1, recheck 3: the f32 rule is stated per binding and for the core trait (section below); no per-function prec... |
| D6.4 | no | F1 stays open: F1, recheck 3: each of the 34 pub fn has a Rust doctest (R2-5 inventory); R3-4: the crosswalk lists 14 types, ... |
| D6.5 | SKIPPED | not checked in this row (document or inspection evidence of recheck 4 was not read again) |
| D7.1 | SKIPPED | not checked in this row (document or inspection evidence of recheck 4 was not read again) |
| D7.2 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: R2-6: per-function bound, scale class and measured headroom are recorded in "Bound audit (R2-6)" (tests/sverif... |
| D7.3 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: F1, fix R3-5: the scalar S retry (16 functions, 96 fresh calls) is now generator output (`#S` rows of tests/sv... |
| D7.4 | SKIPPED | not checked in this row (document or inspection evidence of recheck 4 was not read again) |
| D7.5 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: R2-6: no ignored test exists (scanned by route_coverage_and_ignored_tests_are_recorded); each function has rou... |
| D7.6 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: R2-6: tests/sverif.rs isolated_harness_rejects_wrong_signs_slopes_branches_and_unstable_forms rejects wrong si... |
| D7.7 | SKIPPED | not checked in this row (document or inspection evidence of recheck 4 was not read again) |
| D7.8 | yes | rerun at head: `cargo test --offline --test sverif` passes; evidence of recheck 4 stays: F2 closed by R2-6: matlab/tests/test_pkg.m packages into the first writable temporary folder outside the check... |
| D1.14 | yes | tests/sverif.rs quality_edges_and_properties_both_types and new_points_match_mpmath_* call the eight functions in f64 and f32 |
| D1.15 | SKIPPED | not checked in this row |
| D1.16 | SKIPPED | not checked in this row |
| D1.17 | SKIPPED | not checked in this row |
| D1.18 | SKIPPED | not checked in this row |
| D1.19 | SKIPPED | the plain forms rhw and cw are called in tests; the _u and _propagate forms are not checked in this row |
| D1.20 | SKIPPED | not checked in this row |
| D1.21 | SKIPPED | tank_event_time_lin and event_step compile in tests; the curve form and eps_run_curve_* are not checked in this row |
| D1.22 | SKIPPED | not checked in this row |
| D1.23 | SKIPPED | not checked in this row |
| D1.24 | SKIPPED | reynolds_batch, minor_loss_batch and batch_kernel compile in tests; sparse_pcg_solve and force_scalar_kernel are not checked in this row |
| D2.25 | yes | new_points_match_mpmath_f64 and _f32: 10 fresh points, mpmath 50 digits |
| D2.26 | yes | new_points_match_mpmath_*; quality_edges: kw = kf gives kf/r |
| D2.27 | yes | quality_edges_and_properties_both_types (exact weighted mean) |
| D2.28 | yes | new_points_match_mpmath_* |
| D2.29 | yes | new_points_match_mpmath_*; points at time = travel_time (1 +- 1e-6..1e-2); quality_edges: before and at the front |
| D2.30 | no | F3: tank_cmix_step with net flow below 1e-4 of the inflow, input [54.368446350097656, 1.0741833448410034, 2.682156801223755, 0.10990021377801895, 0.10989946871995926, 175.2897186279297]: expected 1.5539325027874684 (f64 found 1.5539325027802684, f32 found 1.5509402751922607). Other 7 points of the family pass. Tests: tank_cmix_step_near_zero_net_flow_f64 and _f32 (ignored, F3) |
| D2.31 | yes | quality_edges_and_properties_both_types (whole, partial and oldest/newest draws) |
| D2.32 | yes | new_points_match_mpmath_* (round tank, both flow directions) |
| D2.33 | SKIPPED | curve_tank_event_time_lin is not checked in this row; event_step minimum is checked in tank_event_edges_both_types |
| D2.34 | yes | new_points_match_mpmath_* (h and dh/dq) |
| D2.35 | yes | new_points_match_mpmath_*: value h only, on each side of Re 2000 and 4000 (the derivative is not compared: it is not stated whether it holds f fixed) |
| D2.36 | SKIPPED | not checked in this row |
| D2.37 | SKIPPED | not checked in this row |
| D2.38 | yes | batch_matches_scalar_in_both_types_and_kernels (bit equality, 9 elements, both types) |
| D2.39 | SKIPPED | not checked in this row |
| D2.40 | SKIPPED | not checked in this row |
| D2.41 | SKIPPED | not checked in this row |
| D2.42 | SKIPPED | not checked in this row |
| D3.24 | yes | quality_edges_and_properties_both_types (0, negative, NaN, infinity); subnormal and largest finite value are not tested |
| D3.25 | yes | quality_edges_and_properties_both_types |
| D3.26 | yes | quality_edges_and_properties_both_types |
| D3.27 | SKIPPED | round tank checked in tank_event_edges_both_types; curve form and the case outside the curve are not checked in this row |
| D3.28 | yes | law_variant_edges_both_types: odd in q, continuity at Re 2000 and 4000 within 1 percent for a relative Re step of 2e-4 |
| D3.29 | SKIPPED | not checked in this row |
| D3.30 | yes | batch_matches_scalar_in_both_types_and_kernels (short slice, one bad element) |
| D3.31 | SKIPPED | not checked in this row |
| D3.32 | SKIPPED | not checked in this row |
| D3.33 | SKIPPED | not checked in this row |
| D3.34 | SKIPPED | not checked in this row |
| D4.17 | yes | quality_edges_and_properties_both_types |
| D4.18 | yes | quality_edges_and_properties_both_types |
| D4.19 | yes | quality_edges_and_properties_both_types |
| D4.20 | SKIPPED | not checked in this row |
| D4.21 | SKIPPED | batch_kernel is read; force_scalar_kernel is not run in this row |
| D4.22 | SKIPPED | event_step minimum checked; the level at the cut is not checked in this row |
| D4.23 | yes | law_variant_edges_both_types (within 0.2 percent) |
| D4.24 | SKIPPED | not checked in this row |
| D4.25 | SKIPPED | not checked in this row |
| D4.26 | SKIPPED | not checked in this row |
| D5.18 | SKIPPED | not checked in this row |
| D6.6 | yes | each of the 81 added names occurs in docs/bibliography/functions.toml or docs/missing-citations.txt (grep); generic names such as new and solve match by name only |
| D6.7 | SKIPPED | not checked in this row |
| D7.9 | yes | new_points_cover_every_new_family_with_ten_fresh_points; tools/sverif/fresh_points.py new_rows skips any pair of tests/fixtures/ and tests/data/; no new family has a fixture |
| D7.10 | yes | two ignored tests, both name F3 and fail with --ignored |

Grade: the lowest grade of the open findings F1 (B), F3 (C) and F4 (B) is C.

## Recheck 6

Base commit: 2959f1f21a4469969b18a7fda53d20448adc6b6d. Assessment date: 2026-12-31.
This task changes verification evidence only. Every previously negative or skipped statement was
revisited using the commands or source comparisons below. A passing existing test is not evidence
for an output, precision, edge case or independent route it never checks.

### Current finding register

| Finding | State | Grade | Evidence and remaining limit |
|---|---|---|---|
| F1 | limit | B | D1.10 cannot be closed from the supplied permitted sources: solver material remains not read and standards remain forbidden. This limit retains B. Other F1 coverage work stays open: D1.11 scope text, D5.1/D5.17 C/Go replay and D6.1/D6.3/D6.4 item documentation. |
| F2 | closed | A | Compared matlab/tests/test_pkg.m outside_temp_dir with the reported failure: canonical checkout paths are rejected before selecting an external writable temporary folder. build_pkg still rejects checkout output. Runtime package/gate confirmation is left to factory tests; no new full-gate pass is claimed. |
| F3 | closed | A | Both near-zero-net regression tests and the zero-versus-tiny-net test pass in tests/sverif.rs. Independent regenerated mpmath rows retain these cases. quality, uncertain_quality and plain_api_unchanged also pass. |
| F4 | open | B | The table names the remaining fresh, independent and both-type checks. Existing finite-difference, fixture and f64-only tests do not establish the missing claims. mpmath imports here, so unavailable mpmath is no longer a reason to defer this work. |
| API-pin | closed | A | plain_api_unchanged: 5 passed, including pinned_lines_are_all_present_and_unchanged; no pin data was regenerated in this recheck. |

The lowest open/limit grade is B. No remaining numerical failure was observed in the focused runs.
The F4 rows marked no describe insufficient proof, rather than demonstrated wrong values.
D1.11 is an obsolete scope statement, not a request to remove implemented APIs or rewrite the plan.

### Fresh execution evidence

Commands run from the repository root unless a directory is named. Cargo commands use
`nice -n 10 cargo`, `--offline --locked -j 2`; no dependency was installed.

- `cargo test --test sverif --test plain_api_unchanged --test quality --test uncertain_quality`:
  base suites pass 44, 5, 6 and 5 tests respectively, no ignored tests. The added current-grade
  regression first failed on the base report with `current recheck`; the final verification suite
  passes 45 tests, zero failed/ignored. `cargo test --test sverif -- --ignored` runs zero tests.
- `cargo test -p ricemath-fluid-network-capi --test replay --test mutants_1_fault_of`:
  5 and 13 passed; structural exclusions remain, but C NoConvergence and output-preservation witnesses pass.
- `cargo test --test controls --test inp_sections --test eps_curve --test tank_event
  --test uncertain_darcy --test uncertain_rest --test uncertain_pump --test uncertain
  --test batch --test batch_simd --test gga --test inp --test bibliography --test fn_docs
  --test doc_examples`: respectively 11, 7, 3, 5, 6, 7, 2, 13, 4, 0, 5, 5, 12, 7 and 21 passed.
  The default-feature batch_simd run has zero tests and is not SIMD evidence.
- `cargo test --features simd --test batch_simd`: 1 passed, both types, including forced scalar.
- `cargo test --no-default-features --test sverif`: 45 passed, zero failed/ignored.
- `cargo test --doc`: 140 passed, zero failed/ignored; doctest execution and compilation each below two seconds.
- In go/: `nice -n 10 go test -count=1 -timeout=55s ./...`: package passes (3.971 s).
- `python3 -I tools/check_fixtures.py`: 13 files match MANIFEST.
- `python3 -I tools/check_specs.py`: 16 specs, 31 functions, 31 implemented, all consistent.
- `python3 -I tools/bibliography.py --check`: bibliography: ok.
- `python3 -I tools/check_basics.py`: basics: ok; `python3 -I tools/lint/check_fn_docs.py`:
  public function docs: ok. `cargo fmt --all --check` and focused `cargo clippy --test sverif -- -D warnings` pass.

### Regeneration and source comparisons

`python3 -I -c 'import mpmath'` succeeds, so the fallback interpreter is unnecessary.
`python3 -I tools/sverif/fresh_points.py --out /tmp/sverif-recheck-fresh.tsv` exits zero.
Installed versions are Python 3.14.6, mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3;
these differ from the retained header versions. The 402 lines differ in two metadata lines and
one pattern_factor decimal rendering, whose last displayed digit differs by 1e-16.
All input tuples, output counts, other scalar/network values, high-precision S rows and new-family
rows are unchanged. The rendering difference is within the declared bound; byte identity is not claimed.
The UTC generator date is 2027-01-01; the assessment uses the local session date above.
No generated file was replaced. fluids is absent, and no fresh fluids X check is claimed.

Source inspections: capi/tests/replay.rs EXCLUDED retains the four structural omissions;
go/replay_test.go errorMatches lacks NoConvergence; go/gga_test.go uses default options.
The source-derived public-item crosswalk still agrees with the report and records its actual gaps.
The bibliography checker validates entries/methods and reading-status declarations; it does not turn
read: none into an independent literature check. Upstream inventory is a provenance limit, not a
follow-up asking another task to read forbidden material.

### Reproduce the Python exception check

After the debug C-library build named above, this command checks mappings directly without pytest.
It covers mapping behavior, not eight distinct failures triggered by native public calls.

```sh
python3 -I - <<'PYCODE'
import os
import subprocess
import sys
from pathlib import Path
sys.path.insert(0, str(Path("python").resolve()))
os.environ["RICEMATH_FLUID_NETWORK_LIB"] = str(
    Path("target/debug/libricemath_fluid_network_capi.so").resolve()
)
from pyrmathfluidnetwork import _errors, _native
Detail = _native.TYPES["FluidnetworkErrorDetail"]
names = ["invalid_input", "singular", "no_convergence", "no_value",
         "parse", "null_pointer", "panic", "unknown"]
for kind in range(1, 9):
    for status, position in [(kind, None), (kind + 3 * 256, 2)]:
        try:
            _errors.check(status, Detail())
        except _errors.FluidNetworkError as error:
            assert type(error) is _errors.ERRORS[kind - 1]
            assert isinstance(error, (ValueError, ArithmeticError, RuntimeError))
            assert (error.status, error.kind, error.position) == (status, kind, position)
            assert error.kind_name == names[kind - 1]
        else:
            raise AssertionError("missing exception")
env = dict(os.environ, RICEMATH_FLUID_NETWORK_LIB="/nonexistent/sverif-library.so")
code = "import sys; sys.path.insert(0, 'python'); import pyrmathfluidnetwork"
result = subprocess.run([sys.executable, "-I", "-c", code], env=env,
                        capture_output=True, text=True, check=False)
assert result.returncode != 0
assert "LibraryNotFoundError" in result.stderr
assert "RICEMATH_FLUID_NETWORK_LIB" in result.stderr
print("Python error mapping: 16 cases passed; missing-library case passed")
PYCODE
```

Observed output: `Python error mapping: 16 cases passed; missing-library case passed`.

### Current statement table

Earlier yes evidence is retained explicitly where this recheck did not rerun its entire binding surface.
The table revisits all previous no and SKIPPED rows and records the narrower result of each check.

Counts: 124 yes, 35 no, 2 SKIPPED; 161 statements.

| Id | Result | Evidence or remaining gap |
|---|---|---|
| D1.1 | yes | Retained recheck-5 evidence; tests/sverif.rs compiles both Float types and model/result structures; src/model.rs and src/error.rs declarati... |
| D1.2 | yes | Retained recheck-5 evidence; src/linalg.rs unit tests exercise LDLT in both types; model checks and tests/sverif.rs compile the promised ca... |
| D1.3 | yes | Retained recheck-5 evidence; tests/sverif.rs oracle_call compiles the seven spec interfaces for both types; all fresh_points_both_types cal... |
| D1.4 | yes | Retained recheck-5 evidence; tests/sverif.rs oracle_call compiles pump/demand interfaces for both types; fresh replay passes.... |
| D1.5 | yes | Retained recheck-5 evidence; tests/sverif.rs oracle_call compiles tank/pattern interfaces for both types; fresh replay passes.... |
| D1.6 | yes | Retained recheck-5 evidence; tests/sverif.rs solve_network/solve_eps compile Law, GGA and EPS caller buffers for both types; fresh replay p... |
| D1.7 | yes | Retained recheck-5 evidence; tests/inp.rs replay_f64/f32 and exact_unit_definitions exercise the public reader types and functions; workspa... |
| D1.8 | yes | Retained recheck-5 evidence; tests/sverif.rs imports later friction/pump functions through their modules; all both-type calls compile and r... |
| D1.9 | yes | Retained recheck-5 evidence; tests/sverif.rs imports all five tank additions through tank; both-type calls compile and replay.... |
| D1.10 | SKIPPED | F1 limit: PROVENANCE.md still marks solver manuals/source not read, standards never. No permitted upstream inventory is supplied. No prohibited source was read; this limit retains B. |
| D1.11 | no | F1 scope-document mismatch: README.md now advertises controls, quality, sparse solving and section writing; PLAN.md still calls these scope cuts. These APIs exist. The old exclusion statement is not a current release inventory; no implementation failure is inferred. |
| D1.12 | yes | Retained recheck-5 evidence; grep of todo!/unimplemented!/panic! in src/ found none; tools/check_specs.py ran (see gate); public-function d... |
| D1.13 | yes | Retained recheck-5 evidence; Cargo.toml has libm only; src/lib.rs forbids unsafe and selects no_std; gate checks std/no_std, clippy and the... |
| D2.1 | yes | Retained recheck-5 evidence; tests/sverif.rs fresh_points_both_types: hazen_williams_resistance and loss, 6 and 12 values vs route O... |
| D2.2 | yes | Retained recheck-5 evidence; tests/sverif.rs fresh_points_both_types: reynolds, 6 points vs route O... |
| D2.3 | yes | Retained recheck-5 evidence; tests/sverif.rs fresh_points_both_types: darcy_friction_factor, 6 points at both knots and main range... |
| D2.4 | yes | Retained recheck-5 evidence; tests/sverif.rs fresh_points_both_types: darcy_weisbach_loss loss and slope, 12 values... |
| D2.5 | yes | Retained recheck-5 evidence; tests/sverif.rs: Colebrook: six calls, factor by 60-digit implicit root and slope by mpmath.diff; fresh_points... |
| D2.6 | yes | Retained recheck-5 evidence; tests/sverif.rs: Churchill and Haaland: six calls each against their own 60-digit defining expressions; fresh_... |
| D2.7 | yes | Retained recheck-5 evidence; tests/sverif.rs fresh_points_both_types: manning_loss loss and slope, 12 values... |
| D2.8 | yes | Retained recheck-5 evidence; tests/sverif.rs fresh_points_both_types: minor_loss loss and slope, 12 values... |
| D2.9 | yes | Retained recheck-5 evidence; tests/sverif.rs fresh_points_both_types: pump_curve_one_point, 18 values... |
| D2.10 | yes | Retained recheck-5 evidence; tests/sverif.rs: Three-point fit: six calls including three near-equal flow pairs; all coefficients replayed a... |
| D2.11 | yes | Retained recheck-5 evidence; tests/sverif.rs: Gain and slope: six curves/speeds with c below, equal to and above one; zero-flow finite-slop... |
| D2.12 | yes | Retained recheck-5 evidence; tests/sverif.rs: Inverse flow and slope: six fresh calls at heads below shutoff, including zero head and near-... |
| D2.13 | yes | Retained recheck-5 evidence; tests/sverif.rs: pressure_demand: six fresh calls below, at and inside pressure branches; emitter_flow retains... |
| D2.14 | yes | Retained recheck-5 evidence; tests/sverif.rs: tank_area, tank_volume, tank_step: six calls each; area, volume, interior steps and both clam... |
| D2.15 | yes | Retained recheck-5 evidence; tests/sverif.rs: pattern_factor: six fresh factor/time calls including nonbinary step and long time; independe... |
| D2.16 | yes | Retained recheck-5 evidence; tests/sverif.rs: curve_tank_volume and curve_tank_level: six fresh monotone curves each, including knots and f... |
| D2.17 | yes | Retained recheck-5 evidence; tests/sverif.rs: tank_fill_time, curve_tank_fill_time and curve_tank_step: six calls each, signed inflows, dir... |
| D2.18 | yes | Retained recheck-5 evidence; tests/sverif.rs: pipe_loss: six signed-flow calls covering every Law with positive minor coefficients; both ou... |
| D2.19 | yes | Retained recheck-5 evidence; tests/sverif.rs: gga_solve: six fresh two-junction loop networks, all heads and flows replayed against the 60-... |
| D2.20 | yes | Inspected src/gga.rs gga_solve and slopes: open initial flow is area(diameter), slope floor is max(sqrt(eps)*largest, MIN_POSITIVE), stopping checks current and preceding change. tests/gga.rs: 5 pass. Standard options remain sqrt(eps), 100. |
| D2.21 | yes | Retained recheck-5 evidence; tests/sverif.rs: eps_run: six fresh reservoir/tank/junction models, three hydraulic steps with changing demand... |
| D2.22 | yes | Retained recheck-5 evidence; tests/sverif.rs: inp_counts and inp_read: six fresh ASCII texts encoded in TSV, all six supported sections; ev... |
| D2.23 | yes | Retained recheck-5 evidence; tests/inp.rs: flow_unit_factor: fixture replay checks all ten fixed unit variants against the exact-definition... |
| D2.24 | yes | Retained recheck-5 evidence; Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. work_len_matches_checked... |
| D3.1 | yes | Retained recheck-5 evidence; tests/sverif.rs: every_nonfinite_argument_f64/f32 checks each scalar and nested float field; eps_properties_bo... |
| D3.2 | yes | Retained recheck-5 evidence; tests/sverif.rs: finite_edge_matrix_both_types: each argument alone at signed zero, -1, signed smallest subnor... |
| D3.3 | yes | Retained recheck-5 evidence; tests/sverif.rs: first_invalid_argument_across_the_matrix; tests/law.rs: invalid_inputs_and_check_order.... |
| D3.4 | yes | Retained recheck-5 evidence; Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. per_function_result_over... |
| D3.5 | yes | Retained recheck-5 evidence; tests/sverif.rs: representable_loss_survives_resistance_overflow: independent velocity-form loss for a tiny pi... |
| D3.6 | yes | Retained recheck-5 evidence; Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. one_sided_knot_slopes_an... |
| D3.7 | yes | Retained recheck-5 evidence; Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. colebrook_endpoint_domai... |
| D3.8 | yes | Retained recheck-5 evidence; tests/sverif.rs: finite_edge_matrix_both_types; tests/friction_explicit.rs: replay_and_properties_f64/f32 chec... |
| D3.9 | yes | Retained recheck-5 evidence; tests/sverif.rs: finite_edge_matrix_both_types; fresh_loss_properties_both_types: zero K, positive-only parame... |
| D3.10 | yes | Retained recheck-5 evidence; Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. near_equal_head_fits (R2... |
| D3.11 | yes | Retained recheck-5 evidence; Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. one_sided_knot_slopes_an... |
| D3.12 | yes | Retained recheck-5 evidence; tests/pump_inverse.rs: fixture_rows_f64/f32 checks shutoff errors; tests/sverif.rs matrices validate inverse p... |
| D3.13 | yes | Retained recheck-5 evidence; tests/demand.rs: demand_is_continuous_at_both_limits and emitter_flow_and_slope_are_zero_at_and_below_zero; ex... |
| D3.14 | yes | Retained recheck-5 evidence; tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks inward/outward and crossing steps at both... |
| D3.15 | yes | Retained recheck-5 evidence; tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks period repetition; tests/tank.rs replays ... |
| D3.16 | yes | Retained recheck-5 evidence; Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. curve_errors_come_before... |
| D3.17 | yes | Retained recheck-5 evidence; tests/sverif.rs: finite_edge_matrix_both_types covers zero inflow and fresh_storage_and_pump_properties_both_t... |
| D3.18 | yes | Retained recheck-5 evidence; tests/gga.rs: errors_and_slice_names checks the closed-pipe island and fixture_networks_conserve_flow_and_head... |
| D3.19 | yes | Retained recheck-5 evidence; Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. topology_validation_name... |
| D3.20 | yes | Retained recheck-5 evidence; tests/gga.rs: errors_and_slice_names checks NoConvergence { iterations: 1 } and callback error propagation.... |
| D3.21 | yes | Retained recheck-5 evidence; tests/sverif.rs: eps_properties_both_types checks full tank clamping with continuing flow and rejects invalid ... |
| D3.22 | yes | Retained recheck-5 evidence; Recheck 3: `cargo test --offline --test sverif` gives 28 passed, 0 failed, 0 ignored. reader_lexical_and_error... |
| D3.23 | yes | Retained recheck-5 evidence; tests/sverif.rs matrices and representable_loss_survives_resistance_overflow cover InvalidInput/NoValue; tests... |
| D4.1 | yes | Retained recheck-5 evidence; tests/sverif.rs: fresh_loss_properties_both_types: signed sweep for all four loss laws; bitwise oddness and nu... |
| D4.2 | yes | Retained recheck-5 evidence; tests/sverif.rs: fresh_loss_properties_both_types: length scaling, resistance form, n*h/q slope, diameter and ... |
| D4.3 | yes | Retained recheck-5 evidence; tests/darcy.rs: laminar_loss_linear_in_flow and turbulent_friction_monotonic use independent caller inputs.... |
| D4.4 | yes | Retained recheck-5 evidence; tests/colebrook.rs: close_to_swamee_jain_and_falling and slope_matches_central_difference exercise fresh f64 i... |
| D4.5 | yes | Retained recheck-5 evidence; tests/friction_explicit.rs: replay_and_properties_f64/f32 checks fresh low-Re Churchill and roughness sweeps.... |
| D4.6 | yes | Retained recheck-5 evidence; tests/sverif.rs: fresh_loss_properties_both_types: Manning quadratic scaling, minor K scaling, 2*h/q slopes an... |
| D4.7 | yes | Retained recheck-5 evidence; tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks fitted three-point values, falling gain a... |
| D4.8 | yes | Retained recheck-5 evidence; tests/pump_inverse.rs: inverse_properties_f64/f32 checks independently authored inputs for inverse round trips... |
| D4.9 | yes | Retained recheck-5 evidence; tests/demand.rs: demand_rises_with_pressure_and_stays_in_range, demand_is_continuous_at_both_limits and emitte... |
| D4.10 | yes | Retained recheck-5 evidence; tests/sverif.rs: fresh_storage_and_pump_properties_both_types: independent volume balance, zero inflow and pat... |
| D4.11 | yes | Retained recheck-5 evidence; tests/sverif.rs: fresh_storage_and_pump_properties_both_types checks monotonic volumes and inverse round trips... |
| D4.12 | yes | Retained recheck-5 evidence; tests/sverif.rs: fresh_storage_and_pump_properties_both_types: equivalent constant-area curves give matching s... |
| D4.13 | yes | Retained recheck-5 evidence; tests/law.rs: zero_minor_loss_is_the_major_law and positive_minor_loss_is_the_sum_of_parts check fresh f64 inp... |
| D4.14 | yes | Retained recheck-5 evidence; tests/sverif.rs: call_network and eps_properties_both_types use solve, which checks independent continuity and... |
| D4.15 | yes | Retained recheck-5 evidence; tests/sverif.rs: eps_properties_both_types checks step zero against a separate solve and signed volume balance... |
| D4.16 | yes | Retained recheck-5 evidence; tests/inp.rs: replay_f64/f32 also runs round_trip on independently authored TEXT, including values, units and ... |
| D5.1 | no | F1: C replay suite passes 5 tests; EXCLUDED still contains inp_counts, inp_read, gga_solve, eps_run. Six additional functions refer to smoke.c, and controls have a separate test. Passing inventory checks do not replay the four structural fixture families. |
| D5.2 | yes | Retained recheck-5 evidence; capi/tests/mutants_1_fault_of.rs every_kind_name_keeps_its_numeric_kind_with_position_bits checks kinds 0-8 an... |
| D5.3 | yes | Retained recheck-5 evidence; F1, recheck 3 fix: capi/tests/mutants_1_fault_of.rs checks Singular, Parse, zeroed success detail and null det... |
| D5.4 | yes | Retained recheck-5 evidence; F1, recheck 3 fix: capi/tests/mutants_1_fault_of.rs checks sentinels and zeroed detail for gain/pipe, law, ldl... |
| D5.5 | yes | Retained recheck-5 evidence; wasm workspace given_catalogue_when_checked_then_matches_c_exports and both given_all_functions_when_called_th... |
| D5.6 | yes | Retained recheck-5 evidence; wasm both-precision all-functions Rust tests pass; Node replay compares native core bits for every fixture fun... |
| D5.7 | yes | Retained recheck-5 evidence; wasm all-functions tests and Node replay include structural functions and both precisions; check-types.mjs com... |
| D5.8 | yes | Retained recheck-5 evidence; wasm both-precision all-functions tests and Node replay cover the remaining catalogue; fixture stream requires... |
| D5.9 | yes | Retained recheck-5 evidence; F1, fix R3-2: wasm/tests/replay.mjs checks FluidNetworkError (status, code, input, reason, message) in f64 and... |
| D5.10 | yes | Retained recheck-5 evidence; Go headloss replay test covers the eleven numerical functions in both precisions; gate go test -race exercises... |
| D5.11 | yes | Retained recheck-5 evidence; Go demand_test.go, pump_test.go and tank_test.go replays cover both precisions; gate go test -race exercises t... |
| D5.12 | yes | Retained recheck-5 evidence; Go model/linalg/gga/eps/inp tests exercise structural APIs and both-type fixture replays; gate go test -race e... |
| D5.13 | yes | Retained recheck-5 evidence; Go model_test.go checks nodes, validation and defaults; inp_part5_test.go checks law dispatch; gate go test -r... |
| D5.14 | yes | Retained recheck-5 evidence; Go TestErrors checks every typed error field, text, errors.Is and errors.As; solver/parser tests exercise retu... |
| D5.15 | yes | Retained recheck-5 evidence; F1, recheck 3 (R3-3): python/tests/test_replay.py ran with both environment variables set (command in "Recheck... |
| D5.16 | yes | Fresh direct Python exception check: all eight kinds at unpositioned and positioned statuses preserve class, base, kind, name, status and position; missing library raises LibraryNotFoundError. Synthetic mapping is distinguished from public-call failure coverage. |
| D5.17 | no | F1: Go package tests pass, but inspected go/replay_test.go errorMatches has no NoConvergence branch; go/gga_test.go has only default-options replay. Four structural C exclusions also remain. No all-error replay closure is claimed. |
| D6.1 | no | F1: public_item_inventory_matches_report and public_types_fields_constants_and_examples_crosswalk_matches_report pass, confirming the retained crosswalk: 71 items lack units, 69 lack range and 3 methods/functions lack Errors. |
| D6.2 | yes | bibliography --check prints bibliography: ok; its 12 Rust tests pass, including fabricated direct locators and missing headings rejection. Spec citation blocks and PROVENANCE.md retain read none and missing locators; no new outside source is claimed. |
| D6.3 | no | F1: source crosswalk regression passes; all 39 older functions/methods lack per-item precision statements, although binding-level and trait-level rules exist. |
| D6.4 | no | F1: 140 core doctests pass, but the crosswalk still records 14 older types/fields/constants without a naming example and 30 of 34 functions without a C or Node example. Passing all existing doctests does not fill those gaps. |
| D6.5 | yes | Inspected README.md: caller-owned buffers/data, dense small/medium solve, fixed clamped EPS and reader values kept in input units; explicit statement that the library does not assess adequacy. Obsolete PLAN.md exclusions are recorded at D1.11. |
| D7.1 | yes | check_fixtures: 13 files match MANIFEST. Fresh generator imports only oracle math and independent packages; fixture_inputs excludes fixture/data tuples. Generator rerun succeeds; see regeneration comparison below. No generated input was edited. |
| D7.2 | yes | Retained recheck-5 evidence; R2-6: per-function bound, scale class and measured headroom are recorded in "Bound audit (R2-6)" (tests/sverif... |
| D7.3 | yes | Retained recheck-5 evidence; F1, fix R3-5: the scalar S retry (16 functions, 96 fresh calls) is now generator output (`#S` rows of tests/sv... |
| D7.4 | yes | Read Route coverage (R2-6) and the spec X declarations: reader/EPS lack offline package X, composite pipe laws use component X, tank step/pattern lack X. Fresh fluids import is unavailable and remains explicitly excluded. |
| D7.5 | yes | Retained recheck-5 evidence; R2-6: no ignored test exists (scanned by route_coverage_and_ignored_tests_are_recorded); each function has rou... |
| D7.6 | yes | Retained recheck-5 evidence; R2-6: tests/sverif.rs isolated_harness_rejects_wrong_signs_slopes_branches_and_unstable_forms rejects wrong si... |
| D7.7 | yes | Fresh generator rerun exits 0; fixture/data duplicates excluded in fixture_inputs/new_rows. All argument tuples match retained tuples; one decimal formatting difference is bounded below. Package versions are recorded below; no crate call supplies expected values. |
| D7.8 | SKIPPED | Full gate execution is reserved for factory merge tests by the session rules. Historical green output is not fresh evidence for this head. Focused verification passes; exit zero and final GATE GREEN remain pending. |
| D1.14 | yes | Retained recheck-5 evidence; tests/sverif.rs quality_edges_and_properties_both_types and new_points_match_mpmath_* call the eight functions in f64 and f32 |
| D1.15 | no | F4 coverage gap: uncertain_quality: 5 pass; _u and _propagate calls exist, but the complete both-type typed-client inventory is absent. |
| D1.16 | no | F4 coverage gap: uncertain_darcy: 6 pass; functions are called, but no complete both-type typed-client inventory proves every form. |
| D1.17 | no | F4 coverage gap: uncertain: 13 pass and uncertain_rest: 7 pass; the complete both-type inventory of headloss, Manning and minor forms is not asserted. |
| D1.18 | no | F4 coverage gap: uncertain and uncertain_pump pass; no complete both-type demand/pump client crosswalk exists. |
| D1.19 | no | F4 coverage gap: uncertain and uncertain_darcy exercise RHW/CW forms; fresh both-type coverage of all uncertainty forms is absent. |
| D1.20 | yes | 140 doctests include Output::available, Output::is_available and Output::into_uncertain; all compile and pass. The implementation distinguishes Available and Unavailable without an invented numeric result. |
| D1.21 | no | F4 coverage gap: tank_event: 5 and eps_curve: 3 pass; their curve/EPS cases use f64, so the complete both-type compile/behavior inventory remains unproved. |
| D1.22 | no | F4 coverage gap: controls: 11 pass; Controls clients in that file use f64, leaving the stated both-type verification incomplete. |
| D1.23 | no | F4 coverage gap: inp_sections: 7 pass; readers/writer are called, but the complete both-type client inventory remains absent. |
| D1.24 | no | F4 coverage gap: SIMD both-type test passes, and sparse doctest passes in f64; no complete both-type sparse client crosswalk exists. |
| D2.25 | yes | Retained recheck-5 evidence; new_points_match_mpmath_f64 and _f32: 10 fresh points, mpmath 50 digits |
| D2.26 | yes | Retained recheck-5 evidence; new_points_match_mpmath_*; quality_edges: kw = kf gives kf/r |
| D2.27 | yes | Retained recheck-5 evidence; quality_edges_and_properties_both_types (exact weighted mean) |
| D2.28 | yes | Retained recheck-5 evidence; new_points_match_mpmath_* |
| D2.29 | yes | Retained recheck-5 evidence; new_points_match_mpmath_*; points at time = travel_time (1 +- 1e-6..1e-2); quality_edges: before and at the front |
| D2.30 | yes | F3 closed: tank_cmix_step_near_zero_net_flow_f64, tank_cmix_step_near_zero_net_flow_f32 and tank_cmix_step_net_zero_and_tiny_net_agree all pass without ignores and without widening 256*(eps*scale+tiny). quality 6, uncertain_quality 5 and retained API pins 5 also pass. |
| D2.31 | yes | Retained recheck-5 evidence; quality_edges_and_properties_both_types (whole, partial and oldest/newest draws) |
| D2.32 | yes | Retained recheck-5 evidence; new_points_match_mpmath_* (round tank, both flow directions) |
| D2.33 | no | F4 coverage gap: tank_event::variable_area_time_to_target_level and shortened_step_ends_at_event_level pass in f64; independent fresh numpy and f32 comparisons remain absent. |
| D2.34 | yes | Retained recheck-5 evidence; new_points_match_mpmath_* (h and dh/dq) |
| D2.35 | yes | Retained recheck-5 evidence; new_points_match_mpmath_*: value h only, on each side of Re 2000 and 4000 (the derivative is not compared: it is not stated whether it holds f fixed) |
| D2.36 | no | F4 coverage gap: eps_curve::one_step_matches_mpmath_reference passes four retained f64 rows; this is not fresh both-type independent step verification. |
| D2.37 | no | F4 coverage gap: sparse_pcg_solve doctest passes an f64 residual check. No fresh both-type exact-fraction dense-solve comparison is present; tests/sparse.rs mentioned in edge_inputs.rs is absent. |
| D2.38 | yes | Retained recheck-5 evidence; batch_matches_scalar_in_both_types_and_kernels (bit equality, 9 elements, both types) |
| D2.39 | no | F4 coverage gap: inp_sections::unit_factors_and_conversion passes; the test uses f64 and retained caller values, leaving the fresh both-type independent factor crosswalk incomplete. |
| D2.40 | no | F4 coverage gap: uncertain, uncertain_darcy, uncertain_pump and uncertain_quality suites pass. Most gradients use central differences of the plain crate function; no fresh independent mpmath derivative inventory covers every form/output in both types. |
| D2.41 | no | F4 coverage gap: controls: 11 pass for f64 time/pressure/rules/solve; no independent fresh state-machine model in both types is present. |
| D2.42 | no | F4 coverage gap: inp_sections: 7 pass for section values and write/read; no fresh both-type independent text inventory covers all functions. |
| D3.24 | yes | Retained recheck-5 evidence; quality_edges_and_properties_both_types (0, negative, NaN, infinity); subnormal and largest finite value are not tested |
| D3.25 | yes | Retained recheck-5 evidence; quality_edges_and_properties_both_types |
| D3.26 | yes | Retained recheck-5 evidence; quality_edges_and_properties_both_types |
| D3.27 | no | F4 coverage gap: tank_event::no_event_for_zero_or_away_flow and invalid_inputs_are_errors pass, but the curve target-equals-level/outside-curve matrix in both types is missing. |
| D3.28 | yes | Retained recheck-5 evidence; law_variant_edges_both_types: odd in q, continuity at Re 2000 and 4000 within 1 percent for a relative Re step of 2e-4 |
| D3.29 | no | F4 coverage gap: uncertainty suites pass corner/warning, InvalidStdDev and Plain tests; no complete per-module matrix in both types meets the statement. |
| D3.30 | yes | Retained recheck-5 evidence; batch_matches_scalar_in_both_types_and_kernels (short slice, one bad element) |
| D3.31 | no | F4 coverage gap: sparse solver inspected; its f64 success doctest passes. The zero RHS, singular, short work and one-iteration matrix in both types is missing. |
| D3.32 | no | F4 coverage gap: controls time trigger test passes in f64; exact pressure/rule trigger sides in both types are not covered completely. |
| D3.33 | no | F4 coverage gap: inp_sections tests pass missing-field/capacity/record cases, but no complete per-reader empty/missing/unit/NaN matrix with Parse line assertions in both types exists. |
| D3.34 | no | F4 coverage gap: eps_curve limit-coverage rejection test passes in f64; both-type zero/negative/nonfinite step and end-clamp matrix remains missing. |
| D4.17 | yes | Retained recheck-5 evidence; quality_edges_and_properties_both_types |
| D4.18 | yes | Retained recheck-5 evidence; quality_edges_and_properties_both_types |
| D4.19 | yes | Retained recheck-5 evidence; quality_edges_and_properties_both_types |
| D4.20 | no | F4 coverage gap: uncertain::value_has_the_plain_bits_and_exact_inputs_give_zero and uncertain_rest::f32_forms_keep_native_plain_bits pass; no all-form/all-output both-type zero-standard-deviation inventory exists. |
| D4.21 | yes | With --features simd, tests/batch_simd.rs::vector_and_forced_scalar_kernels_have_scalar_bits passes, both types and default/forced scalar paths; default-feature batch tests pass 4. This execution does not claim a different CPU architecture. |
| D4.22 | no | F4 coverage gap: tank_event::shortened_step_ends_at_event_level passes both round and curve representations in f64; f32 and fresh independent event-cut checks remain missing. |
| D4.23 | yes | Retained recheck-5 evidence; law_variant_edges_both_types (within 0.2 percent) |
| D4.24 | no | F4 coverage gap: inp_sections::write_then_read_round_trips passes for f64 caller text; complete fresh both-type coverage remains missing. |
| D4.25 | no | F4 coverage gap: No sparse/dense both-type comparison test is present. The sparse doctest checks an f64 residual only. |
| D4.26 | no | F4 coverage gap: controls::later_control_wins_and_a_repeat_changes_nothing passes for simple pressure controls; it does not prove apply_rules idempotence in both types. |
| D5.18 | no | F4 coverage gap: Inspected C declarations and wasm catalogue: added curve/event/sparse APIs exist, and Go has section/quality/control modules. No 81-name, four-binding replay crosswalk exists. Missing bindings are not graded as defects; missing verification is F4. |
| D6.6 | yes | Retained recheck-5 evidence; each of the 81 added names occurs in docs/bibliography/functions.toml or docs/missing-citations.txt (grep); generic names such as new and solve match by name only |
| D6.7 | no | F4 coverage gap: fn_docs 7 and core doctests 140 pass. Section headings and compiling examples do not prove units/ranges for every added item; no added-item semantic crosswalk exists. |
| D7.9 | yes | Retained recheck-5 evidence; new_points_cover_every_new_family_with_ten_fresh_points; tools/sverif/fresh_points.py new_rows skips any pair of tests/fixtures/ and tests/data/; no new family has a fixture |
| D7.10 | yes | Verification suite has no ignored tests. cargo test --test sverif -- --ignored runs zero tests; both former F3 regressions run in the normal suite and pass. |

Full gate: not run under this task’s explicit session restriction. The factory must run tools/gate.sh
and verify exit zero and final line GATE GREEN; this report does not attest to that pending result.

SVERIF: B 2026-12-31 2959f1f21a4469969b18a7fda53d20448adc6b6d
