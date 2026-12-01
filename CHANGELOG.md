# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm `sqrt`, `powf`, `ln`, `ln_1p`, `log10`, `exp`,
  `floor`), `Error` with the input checks, the model types `Junction`, `FixedHead`, `Pipe`, `Tank`,
  `Network`, `Options`, `Stats` with `check`, `check_slices`, `work_len`, `GRAVITY`, and the dense LDL^T
  solver `linalg::ldlt_solve`.
- `headloss`: `hazen_williams_resistance`, `hazen_williams_loss` (SI velocity form, with dh/dq), with unit
  tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 20 functions; fixtures for all 22 functions and 8 generated input
  files from an mpmath oracle with an independent second route; fixture and spec checks in the gate.
- Pure mechanics: no design rule and no content of any standard.
