Implement generated JavaScript number forms while preserving the plain API.
Read repository rules and existing wasm generator before changing code.
Add form coverage, edge tests, declarations, and a concise Number types page section.
Run focused wasm tests and applicable lint/generator gate steps; the factory runs the full gate.

Read existing JS slot API and number-form table; added the initial failing suffix-form test. Next: generator and runtime conversion.

Generated scalar forms and declarations; TypeScript is clean. Building wasm for example coverage; checking ratio rounding before edge tests.

Fixed generator argument classification to exclude C output pointers. Generated methods now cover all scalar real-input exports.

43 focused number-form tests pass in under a second. Added package files, Number types examples, and coverage at the existing wasm type-check gate step.

Baseline wrapper reproduced the missing F32 assertion. Native fixture results are ready; replay, uncertainty, package/page tests, clippy and lint checks are running.
Fixture replay passed: 3196 rows have identical bits; uncertainty (84 rows) and curve runs (4 rows) passed. Workspace clippy, rustfmt, TypeScript and lint standard checks passed. Package tests hit a read-only npm cache; retry uses a workspace cache.

Package and README tests pass (14 tests) with a writable npm cache. Updated the language coverage register for newly present scalar forms and added Number types examples to the executable README checks.

All 14 Rust wasm tests passed. The README test now executes the new Number types examples. Added a criterion-named 2^53 + 1 test. The bibliography checker covers Rust public functions only, so JavaScript adapters use the existing scalar methods without separate gap entries.
Complete: 40 generated scalar suffix methods, checked signed-64-bit integer/ratio conversion, declarations, package exports, omission list and executable examples. Final focused checks pass: 44 Node form tests, 14 Rust wasm tests, package/page tests, 3196 bit-identical fixture rows, 84 uncertainty rows, 4 tank-curve rows, all applicable generators, TypeScript, rustfmt, workspace clippy, ruff and lint standard checks. Full gate intentionally left to the factory as required by the session instructions.
