Plan: add _propagate C exports in capi/src/lib.rs via a macro over the Rust *_propagate fns, declare them in the optional header, add C99 test + Rust test.
Reuse Rust uncertainty code; no new maths. Reading Propagated/Output/UncertainError and the export! macros first.
- 2026-12-24T00:16:21Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-edb71ec8f6514d5b8ac9cd0bb9f759fd.md.
Done: exports, header, C99 test, docs, gate line; running tools/gate.sh
- 2026-12-24T00:23:24Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: CHANGELOG.md, capi/include/ricemath_fluid_network_uncertain.h, capi/src/lib.rs, capi/src/uncertain.rs, capi/tests/propagate.c, capi/tests/propagate.rs, docs/c-api.md, docs/worker-notes/demand-edb71ec8f6514d5b8ac9cd0bb9f759fd.md, tools/gate.sh.
- 2026-12-24T00:24:25Z launcher: no commit for 60 s; 574 s elapsed. Files changed so far: CHANGELOG.md, capi/include/ricemath_fluid_network_uncertain.h, capi/src/lib.rs, capi/src/uncertain.rs, capi/tests/propagate.c, capi/tests/propagate.rs, docs/c-api.md, docs/worker-notes/demand-edb71ec8f6514d5b8ac9cd0bb9f759fd.md, tools/gate.sh.
