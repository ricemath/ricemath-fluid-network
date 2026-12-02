Port the thirteen pump and tank APIs with Rust-compatible validation and arithmetic.
Write Go replay and property tests before implementation; keep existing files untouched.
Use generated fixtures as read-only inputs and run focused Go tests plus tools/gate.sh.
Read Rust APIs, tests, and replay helpers; graph index is empty, using named source files. Writing replay tests next.
- 2026-12-02T19:50:47Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-ebfac2f814f5418bab6eb22141c52deb.md, go/pump_test.go, go/tank_test.go.
Replay tests failed on missing APIs as expected. Implemented thirteen functions with explicit rounding and Rust validation order; running replays.
All fixture replays pass with race detection: 321 main rows plus 42 pump inverse, 30 curve and 27 time rows per type. Adding property and validation ports.
All replay counts match the files. Property ports now cover pump fits, slopes, inverses, tank clamps, conservation and pattern periods; checking lint and line budget.
Focused race tests pass, including property ports. Started full tools/gate.sh; reduced duplicated validation while preserving first-error precedence.
Full gate passed Rust checks but staticcheck cache is read-only. Rerunning with caches under /tmp; no configuration files changed.
Fixed lint findings without exceptions; added exact curve knots and fixture round trips. Full gate retry uses writable temporary caches.
Complete: full tools/gate.sh exited 0 with GATE GREEN; race tests, lint and cross builds pass. Only four new Go files and these required notes differ from the dependency head; no property-test ports omitted.
