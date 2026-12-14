Continue the existing C release workflow implementation and resolve the retained gate failure.
Read the repository plan and release workflow checks before changing the runner matrix.
Keep archive targets and release safeguards intact; use the supported macOS runners.
Run the focused Rust workflow tests and tools/gate.sh to verify the result.
Reproduced the retired-runner check failure and a failing Rust regression test for the native macOS target/runner pairs.
Changed the Intel target to macos-15-intel and the Arm target to macos-15, consistent with the existing wheel workflow; next run focused tests and the gate.
All five focused Rust workflow tests pass; the full gate passed the previously failing retired-runner stage and is running its remaining checks.
- 2026-12-14T18:34:38Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/worker-notes/demand-fb85693259c641a8bcf1bedfec26c486.md.
The gate passed Rust, C, JavaScript, Python and shell lint checks and has reached workspace tests; no further source changes are needed so far.
Workspace Rust tests passed the C release workflow checks, including the new regression; the gate continues through integration checks without a new failure.
Workspace tests and checked C documentation examples passed. The gate is compiling the no-default-features host configuration.
The no-default-features tests, documentation build and microcontroller build passed. The gate has reached Go checks and remaining language bindings.
The gate stopped at Go staticcheck because its default cache is on a read-only filesystem. Rerun the unchanged gate with XDG_CACHE_HOME in a writable temporary directory.
The full gate rerun with a writable XDG cache passed workflow checks, lint checks and C release regression tests again; it continues through the remaining checks.
The rerun passed workspace tests, no_std tests and builds, and documentation checks; Go static analysis now runs with the writable cache.
Writable cache resolved the environment failure: Go static analysis reports zero issues and race-detector tests passed. The gate continues.
Go tests and benchmark checks passed; the gate is building its configured cross-platform Go targets.
The gate passed Go cross-builds but failed at git archive piped to tar. The worker resolves git to a shim; checking the installed read-only Git archive path before rerunning the unchanged gate.
Installed /usr/bin/git produced a valid archive. Rerunning the unchanged gate with /usr/bin first in PATH and a writable cache; release workflow tests pass again.
The gate passed Go lint, tests and cross-builds again and reached standalone-module verification using the installed Git binary.
Standalone Go verification passed. C header/export checks, 1183 C smoke checks and static/shared documentation examples passed; the gate built the Python wheel and continues.
Python wheel tests and WebAssembly replay passed. npm pack failed on its read-only default cache; rerun with npm_config_cache in /tmp as well, keeping source changes limited to the runner fix and regression test.
The gate is rerunning with writable Go and npm caches and installed Git; no additional source changes were made.
Current gate run passed release checks, Rust tests, documentation and Go tests; remaining cross-build and binding checks are in progress.
The writable npm cache resolved npm pack: all seven Node package checks passed. C, Python and WebAssembly checks passed; Perl validation is now running.
All 4404 Perl tests passed; MATLAB generated-file, style, lint and metric checks passed. The gate continues with MEX gateway checks.
MATLAB gateway lint and build passed. Octave tests are running; Excel and XLL checks remain after them.
MATLAB tests replayed 2826 native cases across 31 functions and completed local package installation; remaining fixture replay is running.
MATLAB tests completed: 2826 bound fixture rows replayed with zero differences. Excel checks are running next.
Excel checks exposed that placing /usr/bin first selected Node without TypeScript support. Restore the normal Node selection and override only Git through a temporary bin directory; rerun the gate with both writable caches.
Final gate rerun uses the normal TypeScript-capable Node, overrides only Git, and uses writable caches. Workflow regression and release safeguards pass again.
Final rerun passed Rust, documentation and Go checks and reached standalone Go verification with no new failure.
Final rerun passed C, Python, WebAssembly and all Node package checks; Perl validation is in progress with the normal Node path preserved.
Final rerun passed all Perl tests and MATLAB lint/gateway checks; Octave tests are running before Excel and XLL validation.
Octave completed native-case and package tests in the final gate run; fixture replay is in progress and no further source changes are needed.
MATLAB passed with zero replay differences. All 20 Excel tests and the add-in build passed with the correct Node binary; Windows XLL checks are the final gate stage.
Windows XLL cross-build passed; its C static analysis is running before the final Wine harness check.
All gate stages passed through XLL static analysis. Wine failed to create its server directory under read-only /run/user/1000; test the final harness with a writable XDG_RUNTIME_DIR before the final full rerun.
Final verification: five focused Rust workflow tests passed, including a regression that failed before the runner fix. All gate stages through Windows XLL build and static analysis passed.
The gate cannot complete in this sandbox: the final Wine harness exits because /run/user/1000/wine is read-only; XDG_RUNTIME_DIR did not redirect it. No gate checks were weakened or skipped.
Finished with native macOS runners and regression test on disk. Remaining validation is the full gate on a host where Wine can create its server directory; no release, push or tag was made.
