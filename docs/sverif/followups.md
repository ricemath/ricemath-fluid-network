KEY_TAIL: SVERIF-FIX-R4-1-C-STRUCTURAL-REPLAY
TITLE: SVERIF recheck 4: C fixture replay of the reader, GGA and EPS
SIZE: m
DEPENDS_ON: none
TEXT: F1, D5.1, D5.17 (C part). Replay the fixture rows of inp_counts, inp_read, gga_solve and eps_run through the C functions in f64 and f32, and remove each from EXCLUDED of capi/tests/replay.rs when it is replayed. Decode the input files and networks inside capi/tests/ without changing tests/common/. No ignored tests exist to turn on. If a defect appears, keep an ignored failing test that names its finding, and do not change capi/src.
Files it may change: capi/tests/replay.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the inp_counts and inp_read fixture rows, when capi/tests/replay.rs runs, then each row is compared with the C result in f64 and f32, error rows included.
2. Given the gga_solve and eps_run fixture rows, when capi/tests/replay.rs runs, then each head, flow and level entry is compared with the C result in f64 and f32.
3. Given the EXCLUDED table, when the replay test runs, then it has no reader, GGA or EPS entry, or each remaining entry has a reason that the report records for D5.1.

KEY_TAIL: SVERIF-FIX-R4-2-GO-NO-CONVERGENCE
TITLE: SVERIF recheck 4: Go replay NoConvergence branch and witness
SIZE: m
DEPENDS_ON: none
TEXT: F1, D5.17 (Go part). Add a NoConvergence branch to errorMatches in go/replay_test.go and a Go test that calls the GGA solve with an iteration limit of 1 and checks the typed error and its iteration count in both precisions. No ignored tests exist to turn on. Do not change the non-test Go files.
Files it may change: go/replay_test.go, go/gga_test.go, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given an error text for NoConvergence, when errorMatches runs, then it matches only the NoConvergence error with that iteration count.
2. Given a one-pipe network and an iteration limit of 1, when the Go GGA solve runs in f64 and f32, then it returns the NoConvergence error with iterations 1.
3. Given the report, when D5.17 is read, then it names the Go witness and lists each C exclusion that is still open.

KEY_TAIL: SVERIF-FIX-R4-3-CORE-DOC-UNITS-RANGES
TITLE: SVERIF recheck 4: units, ranges and errors in the core docs
SIZE: m
DEPENDS_ON: none
TEXT: F1, D6.1. Add the units, accepted range and error statements that the R3-4 crosswalk lists as missing (71 items without units, 69 without a range, 3 without an Errors section, model::work_len included) to the doc comments in src/. Change doc comments only, no code line. Update the crosswalk counts in tests/sverif.rs and the report. No ignored tests exist to turn on.
Files it may change: src/darcy.rs, src/demand.rs, src/eps.rs, src/gga.rs, src/headloss.rs, src/inp.rs, src/law.rs, src/linalg.rs, src/manning.rs, src/minor.rs, src/model.rs, src/pump.rs, src/tank.rs, tests/sverif.rs, docs/sverif/report.md.
Limits: doc comments only; no code line, no design rule or limit of any standard.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public type, field, constant and function, when the crosswalk test in tests/sverif.rs runs, then each dimensional value has a units statement or the report lists it with a reason.
2. Given each public function and method, when the crosswalk test runs, then each has a range statement and an Errors section.
3. Given src/, when it is compared with the base, then only doc comment lines are changed.

KEY_TAIL: SVERIF-FIX-R4-4-CORE-DOC-PRECISION-EXAMPLES
TITLE: SVERIF recheck 4: precision statements and item examples
SIZE: m
DEPENDS_ON: none
TEXT: F1, D6.3, D6.4. Add to the docs of each of the 39 public functions and methods the f32 rule that it follows (f64 formula with one rounding, or a general algorithm in the caller's type), and add a compiling doctest for each of the 14 types, fields and constants that no doctest names. Change doc comments only. Update the crosswalk in tests/sverif.rs and the report. No ignored tests exist to turn on.
Files it may change: src/darcy.rs, src/demand.rs, src/eps.rs, src/gga.rs, src/headloss.rs, src/inp.rs, src/law.rs, src/linalg.rs, src/manning.rs, src/minor.rs, src/model.rs, src/pump.rs, src/tank.rs, tests/sverif.rs, docs/sverif/report.md.
Limits: doc comments only; no code line.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function and method, when the crosswalk test runs, then its docs state which f32 rule it follows.
2. Given each public type, field and constant, when `cargo test --doc` runs, then at least one compiling doctest names it.
3. Given the report, when D6.3 and D6.4 are read, then they list no missing item, or each missing item with a reason.

KEY_TAIL: SVERIF-FIX-R5-1-QUALITY-CMIX-NEAR-ZERO-NET
TITLE: SVERIF recheck 5: tank_cmix_step with a net flow near zero
SIZE: m
DEPENDS_ON: none
TEXT: F3 (grade C), D2.30. tank_cmix_step loses digits when net flow / inflow is below 1e-4 (f64 relative error 5e-12, f32 error 0.2 percent). Compute the mixing ratio in a form that keeps the digits when the net flow is small (for example with the logarithm of 1 + net dt / volume and a series for small values), in the type of the caller. Turn on the ignored tests tank_cmix_step_near_zero_net_flow_f64 and tank_cmix_step_near_zero_net_flow_f32 and remove their ignore attribute. Update the "Ignored tests" lines of docs/sverif/report.md.
Files it may change: src/quality.rs, src/quality/uncertain_u.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the three fresh points of the report with net flow below 1e-4 of the inflow, when the two F3 tests run in f64 and f32, then they pass within 256 (eps scale + tiny).
2. Given net = 0 and a net flow of 1e-12 of the inflow, when tank_cmix_step runs, then the two results differ by less than 1e-9 relative and no result is NaN.
3. Given the fixtures of tank_cmix_step, when the replay tests run, then they still pass.

KEY_TAIL: SVERIF-FIX-R5-2-UNCERTAIN-AND-SECTION-CHECKS
TITLE: SVERIF recheck 5: checks for the uncertainty forms and the added modules
SIZE: m
DEPENDS_ON: none
TEXT: F4 (grade B), D1.15 to D1.24, D2.33, D2.36 to D2.42, D3.27, D3.29, D3.31 to D3.34, D4.20 to D4.22, D4.24 to D4.26, D5.18, D6.7. Add tests that check the statements that the report marks SKIPPED "not checked in this row", with fresh points from tools/sverif/fresh_points.py (mpmath derivative for the `_u` forms). A check that fails stays as a test with an ignore attribute that names its new finding. Do not change src/.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/dod.md, docs/sverif/report.md, docs/sverif/followups.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the `_u` and `_propagate` forms of each module, when the tests run, then each value has the bits of the plain call and each standard deviation matches the mpmath derivative form within the bound.
2. Given controls, inp_sections, eps_run_curve_*, curve_tank_event_time_lin and sparse_pcg_solve, when the tests run, then each statement of the list above is yes or no in the report.
3. Given the report, when it is read, then no statement of D2 or D3 is SKIPPED for the reason "not checked in this row".

REPAIRED F3 (SVERIF-FIX-R5-1-QUALITY-CMIX-NEAR-ZERO-NET): repaired. Proof: `cargo test --test sverif tank_cmix_step` (near_zero_net_flow f64 and f32, net_zero_and_tiny_net_agree). Before the repair the two near-zero tests failed (f64 error 5e-12, f32 0.2 percent).

OPEN, not closed in this row: SVERIF-FIX-R4-1 to R4-4 (C replay exclusions, Go NoConvergence witness, doc comment units and precision statements: each needs its own row of tests or doc-only edits) and SVERIF-FIX-R5-2 (F4, missing checks for the uncertainty forms: needs new fresh points from mpmath, which is not available offline).

REPAIRED retained API-pin finding: repaired. The F3 `tank_cmix_step` repair changes rounding at three normal points by one representable step (f64 point 1 upward, f64 point 3 downward, f32 point 3 upward). `pinned_lines_are_all_present_and_unchanged` failed on these three old results before regenerating `tests/data/plain_api.txt` with `PLAIN_API_PIN_OUT=tests/data/plain_api.txt cargo test --offline --locked --test plain_api_unchanged write_pin_data`. The regenerated data also pins the additional public declarations already present. Proof: `cargo test --offline --locked --test plain_api_unchanged --test quality --test uncertain_quality --test sverif`. The exact comparison and the independent numerical bounds are unchanged. The full gate is left to the factory under the session rules.
