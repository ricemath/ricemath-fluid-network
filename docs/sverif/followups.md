KEY_TAIL: SVERIF-FIX-R2-1-INDEPENDENT-ROUTES
TITLE: SVERIF recheck 2: complete independent numerical routes
SIZE: m
DEPENDS_ON: none
TEXT: F1, D2 route gaps and D2.24. Add fresh numpy/scipy X and independent S checks for the inverse pump, networks and EPS roots; call fluids only when available, recording unavailable routes explicitly. Compare representable workspace sizes with checked integer calculations and explain overflow counts outside the documented domain. No ignored tests exist to turn on; add named Rust regressions and independent generator checks. Generated values must come from the generator, never hand edits.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh pump/network/tank calls, when independent routes run, then numerical comparisons pass in tests/sverif.rs with route names, command outputs and package versions recorded in docs/sverif/report.md.
2. Given representable workspace sizes and documented overflow exclusions, when tests/sverif.rs checks sizing, then the checked independent expression agrees and the report resolves D2.24 without promising an undocumented overflow return.
3. Given unavailable fluids, when route X is attempted, then the report records the import failure and does not count another route as a fluids call.

KEY_TAIL: SVERIF-FIX-R2-2-EDGE-GAPS
TITLE: SVERIF recheck 2: close remaining edge coverage gaps
SIZE: m
DEPENDS_ON: none
TEXT: F1, D3.4, D3.6, D3.7, D3.10, D3.11, D3.16, D3.19, D3.22. Add explicit per-function result overflow, one-sided knot slopes, Colebrook endpoint domains, near-equal-head fits, exponent-one zero-flow slope, curve-before-query errors, topology validation and reader lexical/error cases. No ignored tests exist to turn on; if a defect appears, retain its ignored failing test with a finding id and do not change core implementation.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, matlab/tests/test_pkg.m, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given both float types and the listed edge cases, when tests/sverif.rs runs, then each branch has an explicit expected outcome from its spec or independently generated oracle.
2. Given simultaneous bad curve and query inputs or invalid topology, when tests/sverif.rs runs, then the first documented error and field are asserted.
3. Given a discovered numerical defect, when the report is read, then it names a reproducible ignored test and grade; otherwise every added test passes in under one second each.

KEY_TAIL: SVERIF-FIX-R2-3-C-REPLAY
TITLE: SVERIF recheck 2: complete C replay and error checks
SIZE: m
DEPENDS_ON: none
TEXT: F1, D5.1, D5.3, D5.4, D5.17. Extend the 12-function C replay to every fixture-backed function/output in both precisions. Check returned Singular, NoConvergence and Parse details as well as existing InvalidInput and NoValue; distinguish ABI-only panic/unknown kind decoding from reachable failure paths. Cover optional detail, zeroed success detail and unchanged failure outputs. No ignored tests exist to turn on.
Files it may change: capi/tests/replay.rs, capi/tests/mutants_1_fault_of.rs, capi/tests/smoke.c, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fixture-backed C functions, when capi/tests/replay.rs runs, then every function/output is compared in f64 and f32 and the report lists any explicit exclusions.
2. Given core errors and optional detail, when capi/tests/mutants_1_fault_of.rs runs, then codes, fields and unchanged output sentinels agree with the contract, and successful calls zero all detail fields.
3. Given ABI-only kinds, when capi/tests/smoke.c runs, then their decoding is checked without claiming that a kind-name check triggers the failure path.

KEY_TAIL: SVERIF-FIX-R2-4-WASM-PYTHON-ERRORS
TITLE: SVERIF recheck 2: verify wrapper error surfaces
SIZE: m
DEPENDS_ON: none
TEXT: F1, D5.9, D5.15, D5.16, D5.17. Add Node checks for FluidNetworkError status/code/input/reason and BAD_CALL; distinguish unreachable panic/unknown statuses. Execute Python's existing 34-function both-precision replay and exception checks through a declared project validation route without adding dependencies or a new pytest suite; record unavailable runtime checks honestly. No ignored tests exist to turn on. Respect the project rule that new criteria are proved in Rust, C or Node.
Files it may change: wasm/tests/replay.mjs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given invalid dispatch and reachable core errors, when wasm/tests/replay.mjs runs, then FluidNetworkError exposes the expected status, code, input and reason in both precisions.
2. Given the existing Python replay, when its available validation route is attempted, then docs/sverif/report.md records the command and outcome for all 34 functions and all exception mappings, or an explicit runtime blocker.

KEY_TAIL: SVERIF-FIX-R2-5-DOCS-SCOPE
TITLE: SVERIF recheck 2: finish documentation and scope inventory
SIZE: m
DEPENDS_ON: none
TEXT: F1, D1.10, D6.1, D6.3, D6.4. Inventory every scoped public item, dimensional field, range/error contract, precision statement and compiling example. Preserve missing locators/read-none citations and the provenance prohibition on reading/running solver sources. Classify unavailable upstream inventory explicitly; never fabricate completeness. No ignored tests exist to turn on.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given scoped public items, when the inventory check in tests/sverif.rs runs, then docs/sverif/report.md records each missing units/range/error/precision/example entry or states none with a checked inventory.
2. Given permitted source provenance, when docs/sverif/report.md is read, then upstream functions are classified only from available permitted sources and unavailable inventory remains explicit.
3. Given documented examples, when the declared Rust/C/Node checks run, then the report identifies which public items each compiling example demonstrates and lists remaining gaps.

KEY_TAIL: SVERIF-FIX-R2-6-VALIDATION-AUDIT
TITLE: SVERIF recheck 2: audit bounds and fault detection
SIZE: m
DEPENDS_ON: none
TEXT: F1 and F2, D7.2, D7.3, D7.5, D7.6, D7.8. Audit per-function/output scales and tolerance factors against specs rather than treating a passing broad-bound replay as proof. Check O/S/X independence and P properties, enumerate ignored tests, and demonstrate rejection of wrong signs, derivatives, branches and unstable formulas using an isolated harness. No ignored tests exist to turn on; do not weaken tolerances to hide a failure. The enabled matlab/tests/test_pkg.m fails under the required repository-local TMPDIR; fix its temporary output setup without weakening the package builder exclusion or changing the gate.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, matlab/tests/test_pkg.m, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given per-spec bounds and output classes, when tests/sverif.rs replays the independent points, then the report records each bound/scale and every unresolved mismatch.
2. Given deliberately wrong signs, slopes, branches and unstable forms, when the isolated checks in tests/sverif.rs run, then each wrong result is rejected without modifying production code.
3. Given O/S/X/P coverage and ignored tests, when the report is read, then every function has independent route evidence or an explicit exception, and each ignored test names an open finding.
4. Given repository-local TMPDIR and cache folders, when matlab/tests/test_pkg.m and the full gate run, then packaging uses an allowed temporary output and the gate exits 0 with GATE GREEN; the builder still rejects checkout output.
