# FNET-MATLAB-3-ERROR-FORMS-AND-FIXTURE-REPLAY

Intent: two-output MATLAB error form and Octave replay of fixture rows with the same bits, codes and detail fields as the Rust core.

Plan: read the call helper, mex core, generated wrappers, fixture result format and part-1 tests. Then implement `[r, err] = f(...)` without a throw, keep the one-output throw, and add `test_errors.m` plus `test_replay.m`. Owner R5(a) widens the row to `gen_mex.py`, `mex_core.c` and regenerated wrappers. Gate must end GATE GREEN. Octave tests under 1 minute. No hand-typed fixture values.

Next: inspect current MATLAB call path and the fixture `R`/`END` line format.
- Owner R5(a) applies: public wrappers declare [result, err], mex returns status/position/detail on two outputs, helper throws Display text only for one output. Kinds in bound fixtures: invalid_input, singular, no_value. Parse is only on unbound inp_*. Implementing that now.
- 2026-12-04T15:28:23Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
- 2026-12-04T15:29:24Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
- 2026-12-04T15:30:26Z launcher: no commit for 60 s; 244 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
- 2026-12-04T15:31:27Z launcher: no commit for 60 s; 305 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
- 2026-12-04T15:32:29Z launcher: no commit for 60 s; 367 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
- 2026-12-04T15:33:30Z launcher: no commit for 60 s; 428 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
- 2026-12-04T15:34:31Z launcher: no commit for 60 s; 489 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
- 2026-12-04T15:35:32Z launcher: no commit for 60 s; 550 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
- 2026-12-04T15:36:32Z launcher: no commit for 60 s; 610 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
- 2026-12-04T15:37:33Z launcher: no commit for 60 s; 671 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
- 2026-12-04T15:38:34Z launcher: no commit for 60 s; 732 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
- 2026-12-04T15:39:37Z launcher: no commit for 63 s; 795 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
- 2026-12-04T15:40:40Z launcher: no commit for 61 s; 858 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
- 2026-12-04T15:41:40Z launcher: no commit for 60 s; 918 s elapsed. Files changed so far: docs/worker-notes/demand-9d1defbbce75410298f34a25daf978f6.md.
