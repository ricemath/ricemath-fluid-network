Inspect the two named test files and lint baselines against the authorized base.
Fix only remaining listed findings while preserving test behavior and arithmetic order.
Run focused lint checks and the gate steps covering the affected tests; the full gate is deferred by the session instruction.
Confirmed all eight diagnostics; both baseline files already omit the named files. Added annotations, strict zip, and checked asyncio command execution. Next: focused lint and native-backed tests.
