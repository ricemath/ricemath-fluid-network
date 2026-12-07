KEY_TAIL: SVERIF-FIX-R3-1-C-REPLAY-AND-ERRORS
TITLE: SVERIF recheck 3: finish C replay, NoConvergence and sentinels
SIZE: m
DEPENDS_ON: none
TEXT: F1, D5.1, D5.3, D5.4. Replay the 13 fixture functions of the EXCLUDED table of capi/tests/replay.rs in f64 and f32, or keep a function excluded only with a reason that the statement accepts. Add a public C witness for NoConvergence with its detail. Add output-sentinel and zeroed-detail checks for gga_solve, eps_run and inp_read. No ignored tests exist to turn on. If a defect appears, keep an ignored failing test that names its finding, and do not change capi/src.
Files it may change: capi/tests/replay.rs, capi/tests/mutants_1_fault_of.rs, capi/tests/smoke.c, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fixture functions, when capi/tests/replay.rs runs, then each fixture function is compared in f64 and f32, or excluded with a reason that the report records.
2. Given a network that does not converge in the iteration limit, when capi/tests/mutants_1_fault_of.rs runs, then the C call returns NO_CONVERGENCE with the iteration count in the detail.
3. Given output sentinels, when gga_solve, eps_run and inp_read fail through C, then the outputs stay unchanged; when they succeed, then the detail is zero.

KEY_TAIL: SVERIF-FIX-R3-2-WASM-ERROR-KINDS
TITLE: SVERIF recheck 3: witness every reachable wasm error kind
SIZE: m
DEPENDS_ON: none
TEXT: F1, D5.9. Add Node witnesses in wasm/tests/replay.mjs for the reachable core kinds Singular, NoConvergence, NoValue and Parse through FluidNetworkError in both precisions. Keep the panic, unknown and null-pointer statuses as read-only checks. No ignored tests exist to turn on.
Files it may change: wasm/tests/replay.mjs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given inputs that cause each reachable core kind, when wasm/tests/replay.mjs runs, then FluidNetworkError has the status of the C kind, its code, input and reason in f64 and f32.
2. Given the report, when D5.9 is read, then it names the Node witness of each reachable kind and the reason for each status that cannot be reached.

KEY_TAIL: SVERIF-FIX-R3-3-PYTHON-RUNTIME-REPLAY
TITLE: SVERIF recheck 3: run the Python replay and exception checks
SIZE: m
DEPENDS_ON: none
TEXT: F1, D5.15, D5.16, D5.17. Run python/tests/test_replay.py with the capi release library and the native fixture results in an environment that permits the two environment variables, and record the command and its output for the 34 functions in both precisions and for the eight exception mappings. Add no dependency and no new pytest suite. No ignored tests exist to turn on.
Files it may change: docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the built capi library and fixture results, when the Python replay runs, then docs/sverif/report.md records the command and the pass count for 34 functions in f64 and f32.
2. Given the eight exception mappings, when their Python checks run, then the report records each mapping as passed, or records the runtime blocker and keeps D5.16 SKIPPED.

KEY_TAIL: SVERIF-FIX-R3-4-DOCS-CROSSWALK
TITLE: SVERIF recheck 3: per-item units, precision and example crosswalk
SIZE: m
DEPENDS_ON: none
TEXT: F1, D6.1, D6.3, D6.4, D1.10. Extend the inventory test to public types, fields and constants. Record for each item its units, range, error and precision statement, and a compiling example, or list the gap. Map the C and Node examples to the items they call. D1.10 stays SKIPPED under the provenance rule. No ignored tests exist to turn on. Do not change src/ docs in this row.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public type, field and constant, when the inventory test in tests/sverif.rs runs, then the report table agrees with the source and lists each missing units, range or error statement.
2. Given each public function, when the inventory test runs, then the report states whether its docs have a precision statement.
3. Given capi/examples/example.c and wasm/js/example.mjs, when the report is read, then it lists the public items each example calls and the items without a compiling example.

KEY_TAIL: SVERIF-FIX-R3-5-FRESH-S-ROUTES
TITLE: SVERIF recheck 3: fresh S route as a test for every function
SIZE: m
DEPENDS_ON: none
TEXT: F1, D7.3. Make the scalar S retry of the report (16 functions, 96 fresh calls) a generator output in tests/sverif/generated/fresh_points.tsv, compared by a Rust test, and record an S route or an explicit exception for every other function. Generated values come from the generator only. No ignored tests exist to turn on.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh points, when the generator runs, then it writes an S value for each scalar function from a route that does not call the crate or the O formula.
2. Given the generated S rows, when tests/sverif.rs runs, then O and S agree within the 1e-40 scale rule and the test runs in under 5 seconds.
3. Given the route coverage section, when the report is read, then each function has fresh S evidence or an explicit exception.
