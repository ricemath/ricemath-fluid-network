# FNET-TANKS-AND-PATTERNS

Intent: implement `tank_area`, `tank_volume`, `tank_step`, and `pattern_factor` in `src/tank.rs` from the module doc, with replay and route P tests in `tests/tank.rs`, and set `spec/tank.yaml` status to implemented.

Why: the stub holds signatures, input rules, and the method; fixtures already exist. Tests come first so they fail before the functions exist, then the functions match the doc order of operations.

Next: read `src/tank.rs`, `spec/tank.yaml`, `tests/headloss.rs`, and the tank decoders in `tests/common/mod.rs`, then write the tests.
