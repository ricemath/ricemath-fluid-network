Implement generated JavaScript number forms while preserving the plain API.
Read repository rules and existing wasm generator before changing code.
Add form coverage, edge tests, declarations, and a concise Number types page section.
Run focused wasm tests and applicable lint/generator gate steps; the factory runs the full gate.

Read existing JS slot API and number-form table; added the initial failing suffix-form test. Next: generator and runtime conversion.

Generated scalar forms and declarations; TypeScript is clean. Building wasm for example coverage; checking ratio rounding before edge tests.

Fixed generator argument classification to exclude C output pointers. Generated methods now cover all scalar real-input exports.

43 focused number-form tests pass in under a second. Added package files, Number types examples, and coverage at the existing wasm type-check gate step.

Baseline wrapper reproduced the missing F32 assertion. Native fixture results are ready; replay, uncertainty, package/page tests, clippy and lint checks are running.
