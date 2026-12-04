Resolve the README merge conflict while preserving both branches intent.
Inspect repository rules and conflict context before choosing the combined text.
Validate the resolved README and run the required repository gate.
Leave Git metadata unchanged; the launcher commits the resolved files.
Resolved the single README conflict by retaining both the MATLAB/Octave and Excel XLL documentation links; validation follows.
README marker and whitespace checks passed, and both linked documents exist. The offline repository gate is running.
Focused Node assertions passed: both documentation links are retained, their targets exist, and README has no conflict markers. Rust tests are compiling in the gate.
Workspace Rust tests and documentation tests passed, including README link checks. The gate now checks no_std and language bindings; no resolution change is needed.
The gate stopped because staticcheck tried to write a read-only home cache. Rerun with tool caches redirected to writable temporary storage; repository code stays unchanged.
The writable-cache rerun passed Go static analysis. Gate validation continues through runtime and binding tests; the README resolution remains complete.
Go race tests passed; the gate is compiling the Go platform matrix. No test failure or additional source edit is required so far.
Go cross builds, C checks, WebAssembly replay, and all 4353 Perl tests passed. MATLAB lint passed; the gate continues through MATLAB and Excel checks.
MATLAB/Octave tests passed, including documentation examples and package installation; native replay reported zero differences. Excel checks are running.
Excel tests passed (20/20). The full gate stopped at unrelated XLL clang-tidy misc-include-cleaner errors: size_t lacks a direct include in excel-xll/src/xll.c and excel-xll/tests/harness.c. Those files are outside this README conflict task.
Finished: README retains both documentation links and has no conflict markers; focused checks and git diff --check pass. Git metadata was not changed; the launcher handles the commit. Full gate limitation is recorded above.
