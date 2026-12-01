//! Cylindrical tanks and demand patterns: the tank area and volume, one explicit time step
//! of the tank level, and the multiplier of a demand pattern at a time.
//!
//! Status: planned. Row `TANKS-AND-PATTERNS` writes this module and its test file
//! `tests/tank.rs`, and sets `status: implemented` in `spec/tank.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes). The tank type is `crate::model::Tank`.
//! Levels in m, flows in m^3/s, times in s.
//!
//! ```text
//! pub fn tank_area<T: Float>(tank: &Tank<T>) -> Result<T, Error>
//! pub fn tank_volume<T: Float>(tank: &Tank<T>, level: T) -> Result<T, Error>
//! pub fn tank_step<T: Float>(tank: &Tank<T>, level: T, inflow: T, dt: T) -> Result<T, Error>
//! pub fn pattern_factor<T: Float>(factors: &[T], step: T, time: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/tank.yaml` | `tank_area`, `tank_volume`, `tank_step`, `pattern_factor` | `values.tsv tank_area`, `tank_volume`, `tank_step`, `pattern_factor` |
//!
//! Input rules (checked first, in this order): `tank.check()` (it names the field); `level`
//! finite and in `[min_level, max_level]` (`level`); `inflow` finite; `dt` finite and
//! greater than 0. `pattern_factor`: `factors` not empty, each finite and not less than 0
//! (`factors`); `step` finite and greater than 0; `time` finite and not less than 0. A
//! result that is not finite: `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, function `tank_step`; `a = crate::model::area(d)`):
//!
//! ```text
//! tank_area = a; tank_volume = a * level
//! tank_step: new = level + inflow * dt / a, then clamped to [min_level, max_level]
//! pattern_factor: i = floor(time / step); m = i - len * floor(i / len) (the period
//!   index, exact for i < 2^24 in f32 and 2^53 in f64); the factor whose index is m
//!   (walk the slice with a float counter: no `as` cast, no indexing)
//! ```
