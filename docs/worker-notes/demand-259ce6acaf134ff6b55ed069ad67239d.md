Resolve the README merge conflict while preserving documentation from both branches.
Inspect the repository plan and permitted sources before changing content.
Run focused documentation checks and the project gate; fix the observed failure within task scope.
Leave Git metadata unchanged so the launcher can commit the resolved files.
The checkout already preserves MATLAB/Octave and both Excel links without merge markers; both focused Octave documentation tests pass. The full gate is running to locate the reported failure before choosing a fix.
The first full gate stopped at Staticcheck because its default cache is read-only in this sandbox. Retrying with XDG_CACHE_HOME under target/cache, without changing gate checks or repository settings.
All five focused Octave documentation/package tests pass, including altered-output rejection and package installation cleanup. Git reports no unmerged entries; the cache-adjusted full gate remains in progress.
The full gate continues with the workspace cache; focused tests and whitespace checks remain green. No additional source edits are justified while validation is still running.
The cache-adjusted full gate has not completed yet; waiting for its exit status before reporting completion. Both README additions remain present and the focused Octave tests have passed.
