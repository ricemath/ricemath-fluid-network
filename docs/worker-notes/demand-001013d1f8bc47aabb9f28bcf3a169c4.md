Continue the existing XLL implementation and resolve the retained gate failures.
Read PLAN.md and AGENTS.md before inspecting the authorized XLL files.
Check the Wine loader failure and include-cleaner findings, then make a scoped fix.
Run the focused XLL harness and the declared tools/gate.sh gate; record results here.
Investigation: existing direct stddef.h includes address retained include-cleaner findings. Checking MinGW TLS runtime dependencies; Windows Rust target is absent on this host.
Confirmed MinGW C11 thread-local DLL imports libgcc_s_seh-1.dll; -static-libgcc removes that external dependency. Applied it to XLL and harness links. Focused clang-tidy passed; full gate is running.
Focused GCC -Werror compilation of xll.c and harness.c and cppcheck passed. Wine probe execution is blocked by the sandbox read-only /run/user runtime directory; real UDF harness also requires the missing Windows Rust target.
The full gate has passed the fixture, spec, docs, formatting, Rust/C lint and script lint checks and is compiling the Rust test suites. Only the two XLL link commands and their explanatory comment were changed.
Full-gate standard Rust tests and all 41 documentation tests passed; no_std and remaining language binding checks are in progress. The runtime dependency fix is limited to the authorized XLL gate section.
First full gate stopped at Go staticcheck because its default cache is outside the writable checkout. Rerun with XDG_CACHE_HOME under target to preserve all gate checks without changing repository settings.
Full gate rerun is active with a writable cache; awaiting completion of all configured checks.
Full gate rerun is active with a writable cache; awaiting completion of all configured checks.
Full gate rerun is active with a writable cache; awaiting completion of all configured checks.
Final: XDG_CACHE_HOME="$PWD/target/gate-cache" nice -n 10 tools/gate.sh exited 0; last line GATE GREEN. XLL lint steps took 19 seconds.
Focused GCC -Werror builds, clang-tidy, cppcheck, shell syntax, and DLL-import regression probe passed; static linking removes libgcc_s_seh-1.dll.
The Windows Rust target is absent, so the real XLL build and UDF harness were SKIPPED. Fresh/kept Wine timings cannot be measured here; Wine additionally encounters an unwritable runtime directory in this sandbox.
Completed the scoped link fix; no fixture, C API signature, core behavior, or API error changes. Excel C API facts: public Microsoft reference, own declarations (owner decision 2026-12-04).
