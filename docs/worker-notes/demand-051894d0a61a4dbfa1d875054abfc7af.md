Inspect the two named test files and lint baselines against the authorized base.
Fix only remaining listed findings while preserving test behavior and arithmetic order.
Run focused lint checks and the gate steps covering the affected tests; the full gate is deferred by the session instruction.
Confirmed all eight diagnostics; both baseline files already omit the named files. Added annotations, strict zip, and checked asyncio command execution. Next: focused lint and native-backed tests.
Focused Ruff now passes; lint-standard check passes with the two existing unrelated Rust exceptions. Building the native C library for the unchanged curve tests and real COBOL examples; preserving default text decoding and newline translation.
All six Python curve cases pass in 0.12 seconds; both real COBOL README examples pass. Checked command success/failure capture and exact arithmetic AST equality against base; no API or fixture edits. Clippy and focused Rust tests are running.
