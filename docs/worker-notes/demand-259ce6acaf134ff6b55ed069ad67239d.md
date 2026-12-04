Resolve the README merge conflict while preserving documentation from both branches.
Inspect the repository plan and permitted sources before changing content.
Run focused documentation checks and the project gate; fix the observed failure within task scope.
Leave Git metadata unchanged so the launcher can commit the resolved files.
The checkout already preserves MATLAB/Octave and both Excel links without merge markers; both focused Octave documentation tests pass. The full gate is running to locate the reported failure before choosing a fix.
The first full gate stopped at Staticcheck because its default cache is read-only in this sandbox. Retrying with XDG_CACHE_HOME under target/cache, without changing gate checks or repository settings.
All five focused Octave documentation/package tests pass, including altered-output rejection and package installation cleanup. Git reports no unmerged entries; the cache-adjusted full gate remains in progress.
The full gate continues with the workspace cache; focused tests and whitespace checks remain green. No additional source edits are justified while validation is still running.
The cache-adjusted full gate has not completed yet; waiting for its exit status before reporting completion. Both README additions remain present and the focused Octave tests have passed.
Validation is still running; no new failure output has arrived. Keeping the resolved README unchanged while awaiting the complete gate result.
The gate reached XLL lint and reproduced misc-include-cleaner errors for size_t in both C files. Both already include stddef.h after the ABI header; checking header ordering before making the minimal gate repair.
Moved stddef.h before all other includes in the two affected XLL translation units so it supplies size_t directly. Running the exact failing clang-tidy command before repeating the full gate; no checks or tests were weakened.
Header ordering alone failed. Clang-tidy exported its exact required fix: include corecrt.h, MinGW runtime owner of size_t. Added that header to both files, restored original include ordering, and restarted the full gate with live stage summaries.
The final gate run has passed Rust, Go, C, WebAssembly and Perl checks and reached MATLAB tests. Waiting for Excel/XLL lint and the Windows harness to verify the direct runtime-header fix.
MATLAB and Excel stages passed; the gate is now checking XLL clang-tidy and cppcheck after successful Windows cross builds. No further edits have been needed.
The runtime-header fix passed XLL lint. The gate then hit a sandbox-only Wine failure: /run/user/1001 is read-only. Retrying the harness with a private target/runtime directory through XDG_RUNTIME_DIR.
Final: README preserves MATLAB/Octave and both Excel links with no unmerged entries. Added corecrt.h directly in the two XLL C files; the full gate passes every stage through XLL lint. All five focused Octave tests pass. The final Wine harness remains unavailable because its server insists on read-only /run/user/1001 despite XDG_RUNTIME_DIR and TMPDIR overrides. Git whitespace checks pass; the launcher owns the commit.
