# Worker notes: FNET-EXTENDED-PERIOD
- Plan: write tests/eps.rs (replay + route P), see it fail, then implement eps_run in src/eps.rs per module doc, set spec status, run tools/gate.sh.
- Why: the row's task; method and input rules are fixed by the module doc.
- t0: read module doc, spec, common helper, gga. Next: tank, model, law.
- Tests failed to compile without the code; after the code all 96 f64 and f32 rows passed. Gate green.
- Compacted code and tests toward the 400-line limit; fixed clippy findings. Final gate: GATE GREEN.
- Step-0 network check repeats the Network::check rules: the joined fixed slice is a buffer whose length is checked later.
