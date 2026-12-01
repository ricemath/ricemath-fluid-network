Implement the INP reader from the existing stub contract.
Write Rust replay and property tests first; confirm they fail before implementation.
Keep changes in the assigned module, spec, tests, and this required progress note.
Run focused tests and the declared gate; preserve fixtures and shared code.
- 2026-12-01T10:02:18Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-0d16f69d4eec4c2d9e3294c9af59e51f.md.
Added replay and property tests; focused test fails on missing INP symbols as expected. Implementing the specified two-pass parser next.
All seven focused Rust tests pass, including both fixture replays. Clippy requires a shorter inp_read; reducing duplication and total added lines before the gate.
Parser and tests pass clippy after helper refactoring. Full gate is running; checking final scope and the row line limit.
- 2026-12-01T10:09:18Z launcher: no commit for 60 s; 510 s elapsed. Files changed so far: docs/worker-notes/demand-0d16f69d4eec4c2d9e3294c9af59e51f.md, spec/inp.yaml, src/inp.rs, tests/inp.rs.
Final: Implemented reader, unit factors, fixture replays and route P checks; full gate passes with GATE GREEN, including no_std and the microcontroller build.
