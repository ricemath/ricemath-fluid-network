# FNET-MATLAB-3-ERROR-FORMS-AND-FIXTURE-REPLAY

Intent: two-output MATLAB error form and Octave replay of fixture rows with the same bits, codes and detail fields as the Rust core.

Plan: read the call helper, mex core, generated wrappers, fixture result format and part-1 tests. Then implement `[r, err] = f(...)` without a throw, keep the one-output throw, and add `test_errors.m` plus `test_replay.m`. Owner R5(a) widens the row to `gen_mex.py`, `mex_core.c` and regenerated wrappers. Gate must end GATE GREEN. Octave tests under 1 minute. No hand-typed fixture values.

Next: inspect current MATLAB call path and the fixture `R`/`END` line format.
