Task: reduce MATLAB slice/buffer binding changes to the 400-line budget.
Preserve existing wrapper behavior and tests; do not change the task plan.
Inspect the merged diff, remove duplication, then run focused checks and tools/gate.sh.
Reused structfun for precision conversion and unified slice buffer staging; focused checks next.
Shape tests, generation check and MATLAB lint pass; buffer result fields now share one emission path.
Rebuilt MEX and replayed 2,826 native cases across 31 functions successfully; reused replay argument decoding.
Gate reached Go lint but staticcheck could not write its sandboxed cache; rerunning with writable cache paths.
- 2026-12-04T14:53:24Z launcher: no commit for 60 s; 516 s elapsed. Files changed so far: README.md, docs/excel.md, docs/worker-notes/demand-6eecd1c7f212488b8fe97df12c516d6c.md, excel/examples/example.ts, excel/tests/docs.test.ts, matlab/generated/ricemath_fluidnetwork_mex_table.h, matlab/src/mex_core.c, matlab/src/ricemath_fluidnetwork_call.m, matlab/src/ricemath_fluidnetwork_guard.m, matlab/tests/test_part1.m, matlab/tests/test_shapes.m, tools/matlab/gen_mex.py.
Writable caches resolved Go lint; race tests pass, cross builds and remaining gate steps running.
Go cross builds, C smoke tests and WASM replay pass; Perl and MATLAB/Excel gate steps remain.
MATLAB C lint found dispatch complexity 23; a two-entry callback table removes the nested conditional.
- 2026-12-04T14:56:58Z launcher: no commit for 60 s; 730 s elapsed. Files changed so far: README.md, docs/excel.md, docs/worker-notes/demand-6eecd1c7f212488b8fe97df12c516d6c.md, excel/examples/example.ts, excel/tests/docs.test.ts, matlab/generated/ricemath_fluidnetwork_mex_table.h, matlab/src/mex_core.c, matlab/src/ricemath_fluidnetwork_call.m, matlab/src/ricemath_fluidnetwork_guard.m, matlab/tests/test_part1.m, matlab/tests/test_shapes.m, tools/matlab/gen_mex.py.
Dispatch table passes C lint; the full gate rebuilt MEX and is running native Octave replay.
Complete: full gate exits 0 with GATE GREEN; MATLAB steps 27 s, 2,826 native cases across 31 functions pass.
