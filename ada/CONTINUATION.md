# Remaining work for FNET-ADA-5

This slice adds the headloss package used by the GGA fixture replay.
It ports both public functions of `src/headloss.rs` and their Rust tests.
The full row needs more than the 400 added lines allowed by the packet.

A dependent continuation must port all three public functions of
`src/darcy.rs`, including the cubic transition and the loss derivative.
It must port `src/gga.rs` with its caller storage, callback errors,
validation order, slope floor, and two-iteration stop rule.
Use the existing Ada model and LDLT packages and this headloss package.
Replay every relevant fixture at both precisions with the Rust bounds.
Port the Rust unit and integration tests, including solver error paths.
Keep each subprogram within 80 lines and finish with `GATE GREEN`.
