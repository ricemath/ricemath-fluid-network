Plan: list C _u/_propagate fns, compare with ada/, add first half Ada overloads + tests.
- 2026-12-25T05:59:38Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-fa2ad556b8ec47eda1d001d986fb1cd7.md.
turn ~10: wrote Ada Emitter_Flow + HW_Resistance overloads (Pressure_Demand + friction not done: plain Ada lacks friction fns). Next: build, tests.
- 2026-12-25T06:01:39Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: ada/src/ricemath_fluid_network-uncertain.adb, ada/src/ricemath_fluid_network-uncertain.ads, docs/worker-notes/demand-fa2ad556b8ec47eda1d001d986fb1cd7.md.
- 2026-12-25T06:02:40Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: ada/src/ricemath_fluid_network-uncertain.adb, ada/src/ricemath_fluid_network-uncertain.ads, docs/worker-notes/demand-fa2ad556b8ec47eda1d001d986fb1cd7.md.
turn ~16: tests written; building AUnit tests next
turn ~30: Ada checks pass (Float+Long_Float) via mini driver; AUnit suite at base fails to compile (eps_checks, not mine). Remaining: pressure_demand, friction/reynolds/DW loss need plain Ada fns first.
