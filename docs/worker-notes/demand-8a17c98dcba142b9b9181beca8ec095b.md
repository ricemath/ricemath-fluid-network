Implement the C99 smoke program and its gate step within the named paths.
Check all exported functions, ABI layouts, values, and complete error details.
Run the layout mutation experiment, restore it, then run the project gate.
The launcher handles commits; record check counts and mutation evidence here.
Read ABI exports, Rust tests, and gate lint; empty CodeGraph index required direct reads. Started C fixture loading and ABI/error helpers.
- 2026-12-03T11:13:38Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-8a17c98dcba142b9b9181beca8ec095b.md.
Added both-precision fixture calls and ABI assertions, parser/solver/error cases, and the C99 gate step; running focused compile now.
Focused C99 build and strict GCC analyzer compile pass. Runtime exposed incorrect smoke expectations for loss validation and flow orientation; correcting test expectations before the gate.
