Implement the MATLAB part 1 gateway and generated scalar wrappers against the current C API.
Read the repository plan, provenance, header, and gate before changing the six task files.
Write Octave tests first, preserve later API additions, and verify generation drift and the full gate.
Current base already contains part 1; added failing tests for malformed fixed arrays, missing struct fields, and incompatible broadcast shapes before fixing input validation.
Added generated validation for fixed arrays and scalar records, plus a stable error identifier for broadcast mismatches; now checking lint and building the focused tests.
Focused tests initially raced the native reference build; rerunning after it finished. Baseline header comparison finds check_slices changed since the named commit; it remains explicitly skipped as a slice form.
