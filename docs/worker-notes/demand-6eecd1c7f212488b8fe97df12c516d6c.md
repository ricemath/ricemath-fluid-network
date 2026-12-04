Task: reduce MATLAB slice/buffer binding changes to the 400-line budget.
Preserve existing wrapper behavior and tests; do not change the task plan.
Inspect the merged diff, remove duplication, then run focused checks and tools/gate.sh.
Reused structfun for precision conversion and unified slice buffer staging; focused checks next.
Shape tests, generation check and MATLAB lint pass; buffer result fields now share one emission path.
Rebuilt MEX and replayed 2,826 native cases across 31 functions successfully; reused replay argument decoding.
Gate reached Go lint but staticcheck could not write its sandboxed cache; rerunning with writable cache paths.
