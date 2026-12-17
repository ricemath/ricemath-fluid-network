# FNET-X31-WATER-QUALITY-TANK-EVENTS-IN-RS-2

Search `src/` for a hydraulic step that stops when a tank hits full, empty, or a control level. If that code is missing, add constant-area and variable-area event times in the Rust crate, with tests and a tank-events section in `docs/expansion/x31-water-quality-tank-events-in.md`.

No Petri change, no logfile reads, no settings files. Tests stay under one minute. Fixtures come from `tools/oracle`, not typed by hand.

- 15:13 start: read AGENTS.md, PLAN.md, and the part-1 expansion note. Next: search tank, eps, and controls for an in-step event time.
- 15:20 search: `tank_fill_time` and `curve_tank_fill_time` exist, but `eps_run` keeps the full step and clamps. No licence ban. Next: add lin and vol event times, a shortened step, oracle rows, and tests.
- 2026-12-17T21:14:38Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-594a9fa62d4e4d00a58e50ad8eb0beeb.md.
- 2026-12-17T21:15:38Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-594a9fa62d4e4d00a58e50ad8eb0beeb.md.
- 2026-12-17T21:16:39Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-594a9fa62d4e4d00a58e50ad8eb0beeb.md.
- 2026-12-17T21:17:39Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-594a9fa62d4e4d00a58e50ad8eb0beeb.md.
- 2026-12-17T21:18:39Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-594a9fa62d4e4d00a58e50ad8eb0beeb.md.
- 2026-12-17T21:19:40Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/worker-notes/demand-594a9fa62d4e4d00a58e50ad8eb0beeb.md.
- 2026-12-17T21:20:40Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: docs/worker-notes/demand-594a9fa62d4e4d00a58e50ad8eb0beeb.md.
- 2026-12-17T21:21:41Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: docs/worker-notes/demand-594a9fa62d4e4d00a58e50ad8eb0beeb.md.
- 2026-12-17T21:22:41Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: docs/worker-notes/demand-594a9fa62d4e4d00a58e50ad8eb0beeb.md.
- 2026-12-17T21:24:12Z launcher: no commit for 60 s; 664 s elapsed. Files changed so far: docs/worker-notes/demand-594a9fa62d4e4d00a58e50ad8eb0beeb.md.
- 2026-12-17T21:25:13Z launcher: no commit for 60 s; 725 s elapsed. Files changed so far: docs/worker-notes/demand-594a9fa62d4e4d00a58e50ad8eb0beeb.md.
- 2026-12-17T21:26:13Z launcher: no commit for 60 s; 785 s elapsed. Files changed so far: docs/worker-notes/demand-594a9fa62d4e4d00a58e50ad8eb0beeb.md.
- 2026-12-17T21:27:13Z launcher: no commit for 60 s; 846 s elapsed. Files changed so far: docs/worker-notes/demand-594a9fa62d4e4d00a58e50ad8eb0beeb.md.
