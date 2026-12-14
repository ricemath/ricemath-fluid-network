I will reduce the existing batch API change to its 400-line budget.
I will preserve the API, scalar equivalence, and length-error coverage.
I will inspect the current files, trim duplication, and run the focused tests and gate.
The existing tests duplicate both function paths; I am replacing them with one shared test template and exhaustive small-length combinations.
The shared tests pass in 0.17 seconds, including all 256 small-length combinations per function and float type; I am trimming repeated user-page prose to meet the total line count.
Gate found that slice copying violates the panic lint; I restored the iterator copy and simplified scalar dispatch and error formatting instead.
Shared tests also hit the 80-line function lint; inlining the result adapter removes the extra line. The change remains within the total budget.
Clippy passes after separating the reference replay helper; the full gate is now running and the complete change has fewer than 400 added lines.
The gate has passed specs, pages, formatting, Rust clippy, and lint checks; C and binding checks are in progress.
- 2026-12-14T20:35:28Z launcher: no commit for 60 s; 304 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/benchmarks.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-b2d6ce9f751b46eda85f1ffde86058f1.md, go/README.md, python/README.md, spec/darcy.yaml.
The gate passed batch tests (4 tests, 0.10 seconds) but failed in tests/sverif.rs:1033: its src file scanner reads the new batch directory as a file.
Stopped with NEEDS_OWNER.json because the one-line scanner fix is outside the allowed paths; budget reduction is complete and the gate has not reached GATE GREEN.
