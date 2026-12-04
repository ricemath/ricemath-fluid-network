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
