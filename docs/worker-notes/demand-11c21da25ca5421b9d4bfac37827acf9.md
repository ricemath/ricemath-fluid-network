I will write the first group of how-to guides using the README paths and crate sources.
Each guide will explain inputs, errors, accuracy, and pitfalls with a runnable public-API example.
I will mirror every Rust example in tests/doc_examples.rs and run the declared gate.
The task plan and shared implementation, fixtures, and generator files will remain unchanged.
The README has no guide links; selected its first five function groups and added runnable examples plus a guide-to-test body comparison that must fail before pages exist.
- 2026-12-01T18:28:15Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-11c21da25ca5421b9d4bfac37827acf9.md, tests/doc_examples.rs.
The guide comparison failed as intended while pages were absent. Five guides now include copied executable examples, input domains, error handling, fixture accuracy, edge cases, and local related links; focused tests are running.
All ten documentation tests passed in under one second of test execution. Guide bodies match the tested examples exactly; the full gate is now checking fixture integrity, formatting, lints, tests, report reproduction, and documentation.
Completed five guides and their runnable examples. The full gate ended GATE GREEN, including default/no_std tests, validation-report comparison, rustdoc, and the microcontroller build; all guide links resolve locally.
