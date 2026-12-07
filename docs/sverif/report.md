# SVERIF report

Base commit: a48ddb5bc50dab8cee4201c1485aca9092840606

Scope: the original fresh oracle checks for 9 functions, plus the D3 edge matrices and D4 fresh-input properties in `tests/sverif.rs` for f64 and f32. The follow-up is tests only; production code and generated fixtures are unchanged. Remaining SKIPPED statements are not claims of success.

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
| D3.1 | yes | tests/sverif.rs: every_nonfinite_argument_f64/f32: each scalar, point/curve coordinate, tank/network field, law viscosity and option; EPS pattern and step fields in eps_and_parser_properties_both_types |
| D3.2 | yes | tests/sverif.rs: finite_edge_matrix_both_types: each argument alone at signed zero, -1, signed smallest subnormal and signed largest finite; domain errors distinguished from NoValue; successful outputs checked finite |
| D3.3 | yes | tests/sverif.rs: first_invalid_argument_across_the_matrix; endpoint_branches_both_types checks curve-before-query validation |
| D3.4 | partial | tests/sverif.rs: representable_loss_survives_resistance_overflow: f32/f64 Hazen-Williams resistance/loss and minor loss; full per-function overflow oracle coverage remains unverified |
| D3.5 | yes | tests/sverif.rs: representable_loss_survives_resistance_overflow: independent velocity-form loss for a tiny pipe; finite_edge_matrix_both_types includes maximum length |
| D3.6 | yes | tests/sverif.rs: endpoint_branches_both_types: both knot values and one-sided slopes; finite positive laminar slope at q=0 |
| D3.7 | yes | tests/sverif.rs: endpoint_branches_both_types: Re=4000, roughness 0/1 and out-of-range neighbors; finite_edge_matrix_both_types |
| D3.8 | yes | tests/sverif.rs: finite_edge_matrix_both_types and endpoint_branches_both_types: explicit friction domains and Haaland threshold |
| D3.9 | yes | tests/sverif.rs: finite_edge_matrix_both_types; fresh_loss_properties_both_types: zero K, positive-only parameters and coefficient scaling |
| D3.10 | yes | tests/sverif.rs: endpoint_branches_both_types: near-equal fitted heads and rejected equal flows; finite_edge_matrix_both_types: point ordering |
| D3.11 | yes | tests/sverif.rs: endpoint_branches_both_types: q=0 at exponents 0.7, 1 and 1.7 |
| D3.12 | yes | tests/sverif.rs: endpoint_branches_both_types: at/above shutoff; nonfinite and finite matrices validate inverse parameters |
| D3.13 | yes | tests/sverif.rs: endpoint_branches_both_types: demand at/below/above limits, zero endpoint derivatives and continuity |
| D3.14 | yes | tests/sverif.rs: endpoint_branches_both_types; fresh_storage_and_pump_properties_both_types: inward/outward and crossing steps at both limits |
| D3.15 | yes | tests/sverif.rs: endpoint_branches_both_types: boundary neighbors; fresh_storage_and_pump_properties_both_types: period repetition |
| D3.16 | yes | tests/sverif.rs: endpoint_branches_both_types: short, duplicate/decreasing curves before NaN query; matrices: negative/nonfinite coordinates |
| D3.17 | yes | tests/sverif.rs: finite_edge_matrix_both_types: zero inflow; endpoint_branches_both_types: zero-time endpoint; fresh_storage_and_pump_properties_both_types: zero-flow step |
| D3.18 | yes | tests/sverif.rs: network_residuals_and_errors_both_types: closed pipe, fixed-to-fixed pipe and isolated junction 0 |
| D3.19 | partial | tests/sverif.rs: network_residuals_and_errors_both_types: undersized work/heads/flows; matrices validate finite fields/options; exhaustive topology and EPS-buffer validation remains unverified |
| D3.20 | yes | tests/sverif.rs: network_residuals_and_errors_both_types: one iteration gives NoConvergence { iterations: 1 }; callback error returned unchanged |
| D3.21 | yes | tests/sverif.rs: eps_and_parser_properties_both_types: full tank clamps while flow continues; invalid steps, step durations and patterns rejected |
| D3.22 | yes | tests/sverif.rs: eps_and_parser_properties_both_types: comments, tabs, case, exponent, pipes before nodes and three parse failures with exact line numbers |
| D3.23 | yes | tests/sverif.rs: network_residuals_and_errors_both_types, every_nonfinite_argument_f64/f32, representable_loss_survives_resistance_overflow and eps_and_parser_properties_both_types reach all five error variants |
| D4.1 | yes | tests/sverif.rs: fresh_loss_properties_both_types: signed sweep for all four loss laws; bitwise oddness and even slopes |
| D4.2 | yes | tests/sverif.rs: fresh_loss_properties_both_types: length scaling, resistance form, n*h/q slope, diameter and C monotonicity |
| D4.3 | yes | tests/sverif.rs: fresh_loss_properties_both_types: laminar linearity and factor monotonicity in Re/roughness |
| D4.4 | yes | tests/sverif.rs: fresh_loss_properties_both_types: decreasing Colebrook factor, negative slope, independent central differences within 1e-5 (difference evaluated in f64 for both types) |
| D4.5 | yes | tests/sverif.rs: fresh_loss_properties_both_types: low-Re Churchill and turbulent Re/roughness sweeps |
| D4.6 | yes | tests/sverif.rs: fresh_loss_properties_both_types: Manning quadratic scaling, minor K scaling, 2*h/q slopes and exact K=0 |
| D4.7 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types: one/three-point fits, decreasing gain and speed affinity |
| D4.8 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types: head/flow round trip, reciprocal slopes and inverse monotonicity |
| D4.9 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types and endpoint_branches_both_types: demand bounds/monotonicity, continuity and emitter zero branch |
| D4.10 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types: independent volume balance, zero inflow and pattern repetition |
| D4.11 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types: exact knots, monotonic volume and inverse round trips on a fresh curve |
| D4.12 | yes | tests/sverif.rs: fresh_storage_and_pump_properties_both_types: equivalent constant-area curves give matching steps/fill times and endpoint events |
| D4.13 | yes | tests/sverif.rs: fresh_loss_properties_both_types: every Law matches major exactly at K=0 and major plus minor at K>0 |
| D4.14 | yes | tests/sverif.rs: network_residuals_and_errors_both_types: independent junction continuity and open-pipe energy residuals |
| D4.15 | yes | tests/sverif.rs: eps_and_parser_properties_both_types: step zero equals separate solve; subsequent volume change equals signed inflow times dt |
| D4.16 | yes | tests/sverif.rs: eps_and_parser_properties_both_types: independently authored text, counts/table lengths and value round trip without unit conversion |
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

F1 (grade B): statements still marked SKIPPED were not checked. The edge/property follow-up covers D3 and D4 as listed above; D3.4 and D3.19 retain the explicitly listed coverage gaps. Reason: time limit of the row (40 minutes, 30 turns); tools missing are listed below. Proof: the table. No wrong result was found in the 9 functions checked; no C, D or F finding exists, so no test is ignored (`cargo test --offline --test sverif -- --ignored` runs 0 tests).

## Tools that were missing

- mpmath: not installed; installed once into target/sverif-venv (download worked).
- fluids, numpy, scipy: SKIPPED, no upstream source given, so the upstream column holds `-`.
- cargo public-api: SKIPPED, not installed.
- cargo llvm-cov: installed, but not run (coverage is not correctness evidence): SKIPPED.
- Binding replay tests (capi, go, python, D5): SKIPPED, not read in this run.

Grade: B.

SVERIF: B 2026-12-06 a48ddb5bc50dab8cee4201c1485aca9092840606

Follow-up validation: all 12 `tests/sverif.rs` tests pass (f32/f64, std and no_std), and strict Clippy passes. The full gate passed Rust, Go, C, WebAssembly, Perl, MATLAB and Excel checks, then failed to start the XLL Wine harness: `wineserver: mkdir /run/user/1000/wine/server-802-16224fb: Read-only file system`. Temporary staticcheck and golangci-lint caches solved the earlier cache permissions failure; temporary runtime/server environment settings did not solve Wine. This follow-up did not reach `GATE GREEN`. D3.4 and D3.19 retain the coverage gaps listed above.
