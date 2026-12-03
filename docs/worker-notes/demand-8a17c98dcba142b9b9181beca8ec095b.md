Implement the C99 smoke program and its gate step within the named paths.
Check all exported functions, ABI layouts, values, and complete error details.
Run the layout mutation experiment, restore it, then run the project gate.
The launcher handles commits; record check counts and mutation evidence here.
Read ABI exports, Rust tests, and gate lint; empty CodeGraph index required direct reads. Started C fixture loading and ABI/error helpers.
- 2026-12-03T11:13:38Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-8a17c98dcba142b9b9181beca8ec095b.md.
Added both-precision fixture calls and ABI assertions, parser/solver/error cases, and the C99 gate step; running focused compile now.
Focused C99 build and strict GCC analyzer compile pass. Runtime exposed incorrect smoke expectations for loss validation and flow orientation; correcting test expectations before the gate.
Mutation experiment: swapped RmInpCounts junctions/reservoirs in Rust, regenerated header, rebuilt library; smoke exited 1 on both offsetof assertions (833 checks). Restored Rust and regenerated the identical original header. Record this experiment and final count in the launcher commit message.
Gate reached clang-tidy and found test-only readability/fixture-parser warnings. Replacing scanf conversions, splitting functions, and checking detail fields explicitly; no lint suppressions.
Mutation test passed its negative criterion and source/header are restored. Fixture parsing now avoids scanf conversion warnings; focused smoke passes 1157 checks after explicit detail-field assertions.
Clang-tidy passes with no suppressions. Running the full project gate, including C sanitizers and cppcheck.
Clang-tidy and sanitizers passed; cppcheck conflated functions expanded on the same macro invocation line. Moved callbacks outside the test macro and added callback-failure output-preservation checks.
Callbacks now use mutable failure counters, satisfying cppcheck without changing their ABI. Re-running all checks through the declared gate.
All 71 exported functions appear in smoke calls after preprocessing. Strict GCC analyzer, clang-tidy, cppcheck, ASan and UBSan pass; 1177 checks run in 0.061 seconds. Full gate is running Rust tests.
Full gate stopped at Go staticcheck because its default cache is read-only. Re-running with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/; no code or gate change needed for this environment limitation.
Native full gate continues with writable build caches; no source changes during validation.
Native full gate continues with writable build caches; no source changes during validation.
Native full gate exits 0 and ends GATE GREEN; 1177 smoke checks.
Missing-cc full gate exits 0 and ends GATE GREEN; missing-cc step prints SKIPPED.
Final: all 71 exports called, 1177 checks, strict C lint and sanitizers green (0.061 s). Swapped RmInpCounts result fields, regenerated header and rebuilt: both offsets failed, exit 1; restored original Rust/header. No library fix needed. Launcher handles commit; record count and mutation evidence.
