# Remaining work for FNET-ADA-6

Done in this slice: `Manning` and `Minor` packages with fixture replay
and ports of the Rust tests (`ada/tests/minor_manning_checks.adb`).

A dependent continuation must port:
- `src/law.rs` (`pipe_loss`, `Law`). It needs `darcy_weisbach_loss`,
  which the FNET-ADA-5 continuation ports first.
- `src/inp.rs` (all public functions: counts, read, flow unit factor),
  with its fixture replay in f64 and f32 and its Rust tests.
Keep each subprogram within 80 lines and finish with `GATE GREEN`.

# Remaining work for FNET-MORE-FUNCTIONS-IN-ADA

Done: plain Ada forms of `reynolds`, `darcy_friction_factor`, `churchill_friction_factor`,
`colebrook_friction_factor`, `haaland_friction_factor`, `darcy_weisbach_loss`,
`darcy_weisbach_loss_cw` and `inp_read` (`Inp.Read`), each with fixture replay.
Open: the same-name `Measured` overloads in `Ricemath_Fluid_Network.Uncertain` for the seven
Darcy functions (C `_u` forms; Rust in `src/uncertain_friction.rs`, `src/darcy/uncertain_u.rs`,
`src/law_variants.rs`). When they exist, empty `NO_ADA_FORM` in `tests/ada_uncertain_coverage.rs`.
