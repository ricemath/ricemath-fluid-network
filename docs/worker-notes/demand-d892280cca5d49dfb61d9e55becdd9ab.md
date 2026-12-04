Implement the MATLAB part 1 gateway and generated scalar wrappers against the current C API.
Read the repository plan, provenance, header, and gate before changing the six task files.
Write Octave tests first, preserve later API additions, and verify generation drift and the full gate.
Current base already contains part 1; added failing tests for malformed fixed arrays, missing struct fields, and incompatible broadcast shapes before fixing input validation.
Added generated validation for fixed arrays and scalar records, plus a stable error identifier for broadcast mismatches; now checking lint and building the focused tests.
Focused tests initially raced the native reference build; rerunning after it finished. Baseline header comparison finds check_slices changed since the named commit; it remains explicitly skipped as a slice form.
Correction to baseline comparison: the historical header has a literally truncated check_slices declaration, rather than evidence of an intentional API signature change; current C source and header agree. No C API is changed by this row.
Expanded native replay from three functions to every bound function in both precisions, including fixed arrays, records, and C error identifiers; checking these against the existing native fixture stream.
All 23 bound calculations now replay successfully in both precisions, including C errors. Extended drift tests to stale and missing generated files. Full gate rerun uses a writable XDG cache after staticcheck hit the sandbox boundary.
Verified the MATLAB gate section with tools simulated absent: every optional tool emits SKIPPED and generated-file checking still runs. Fixed test formatting; no existing gate step or AGENTS text needs alteration because both are already present.
Generated-file mismatch checks and simulated missing-tool skips pass; the full gate has cleared Rust and staticcheck and is running Go race tests. Recording focused test runtime next.
Scope review: changes are limited to the generator, eight regenerated wrappers, call helper, tests, and required worker notes; no gate or AGENTS edits are needed. All three MATLAB lint tools report clean results.
Focused verification: 6/6 Octave blocks pass in 29.26 seconds, replaying 2556 native cases across 23 bound functions. Generated-file check, ruff, mh_style, mh_lint, and mh_metric pass.
Full gate remains in first-time Go cross builds; no failures since redirecting the cache. Final whitespace and generated-output checks pass.
Full gate passed Go cross builds, 1177 C smoke checks, and C documentation examples; Perl checks are running before the MATLAB steps. No changes beyond the named MATLAB paths and required notes.
MATLAB gate steps all pass in 24 seconds, including generated output checks, miss_hit, gcc/clang-tidy/cppcheck, MEX build, and all six Octave blocks. Full gate is finishing the existing Excel checks.
Finished: full project gate exited 0 with GATE GREEN using XDG_CACHE_HOME under target/. All requested part 1 infrastructure is present; validation gaps are fixed and covered. No C API, fixtures, dependency files, or existing gate steps changed.
