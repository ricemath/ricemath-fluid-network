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

## Tools that were missing

- mpmath: not installed; installed once into target/sverif-venv (download worked).
- fluids, numpy, scipy: SKIPPED, no upstream source given, so the upstream column holds `-`.
- cargo public-api: SKIPPED, not installed.
- cargo llvm-cov: installed, but not run (coverage is not correctness evidence): SKIPPED.
- Binding replay tests (capi, go, python, D5): SKIPPED, not read in this run.

Grade: B.

SVERIF: B 2026-12-06 a48ddb5bc50dab8cee4201c1485aca9092840606
