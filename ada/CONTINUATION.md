# Remaining work for FNET-ADA-6

Done in this slice: `Manning` and `Minor` packages with fixture replay
and ports of the Rust tests (`ada/tests/minor_manning_checks.adb`).

A dependent continuation must port:
- `src/law.rs` (`pipe_loss`, `Law`). It needs `darcy_weisbach_loss`,
  which the FNET-ADA-5 continuation ports first.
- `src/inp.rs` (all public functions: counts, read, flow unit factor),
  with its fixture replay in f64 and f32 and its Rust tests.
Keep each subprogram within 80 lines and finish with `GATE GREEN`.
