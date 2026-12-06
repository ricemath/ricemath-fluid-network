KEY_TAIL: SVERIF-FIX-1-FRESH-POINTS-REST
TITLE: SVERIF fix 1: fresh oracle points for the remaining functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (SKIPPED statements D2.5, D2.6, D2.10 to D2.19, D2.21 to D2.24). Extend tools/sverif/fresh_points.py and tests/sverif.rs with fresh points for colebrook, churchill, haaland, pump_curve_three_points, pump_gain, pump_flow_at_head, tank, curve tank, pipe_loss, gga_solve, eps_run, inp and ldlt functions. Files it may change: tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the new tsv rows, when `cargo test --offline --test sverif` runs, then each listed function passes in f64 and f32.
2. Given the report, when read, then D2.5, D2.6 and D2.10 to D2.24 show yes, no or SKIPPED with evidence.

KEY_TAIL: SVERIF-FIX-2-EDGES-AND-PROPERTIES
TITLE: SVERIF fix 2: edge, error and property tests of D3 and D4
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (SKIPPED statements D3.1 to D3.23 except the ones in tests/sverif.rs, D4.1 to D4.16). Add the NaN, infinity, zero, subnormal and range-end matrix per function, and the property tests. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public float argument, when it alone is NaN or infinite, then the call returns InvalidInput with its name.
2. Given a property of D4, when evaluated on fresh inputs, then it holds, or an ignored test names the finding.

KEY_TAIL: SVERIF-FIX-3-BINDINGS-AND-DOCS
TITLE: SVERIF fix 3: binding replay coverage and docs checks (D1, D5, D6, D7)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (SKIPPED statements D1.1 to D1.11, D1.13, D5.1 to D5.17, D6.1 to D6.5, D7.1 to D7.6). Read each replay test of capi, go and python, name each function or error variant not covered; check the f32 rule in the docs. Check only binding surfaces present on the base. Files it may change: docs/sverif/report.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding replay test, when read, then the report names each uncovered function or error variant, or states none.
2. Given each public function doc, when read, then the report says whether it computes in f64 and rounds once or in the caller's type.
