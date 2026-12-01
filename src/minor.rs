//! The minor loss of a fitting (`K v^2 / 2g`) and its derivative.
//!
//! Status: planned. Row `MANNING-AND-MINOR-LOSS` writes this module and its test file
//! `tests/minor.rs`, and sets `status: implemented` in `spec/minor.yaml`. Nothing else is in
//! this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes). SI units: `q` in m^3/s, `diameter` in m, `h` in m.
//!
//! ```text
//! pub fn minor_loss<T: Float>(q: T, diameter: T, k: T) -> Result<[T; 2], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/minor.yaml` | `minor_loss` | `values.tsv minor_loss` |
//!
//! Input rules (checked first, in this order): `q` finite; `diameter` finite and greater
//! than 0; `k` (the loss coefficient) finite and not less than 0. The error names the
//! argument. A result that is not finite: `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, function `minor`; `a = crate::model::area(d)`,
//! `G = crate::model::GRAVITY`):
//!
//! ```text
//! v = q / a
//! h = k * (v * |v|) / (2 * G); g = k * |v| / (G * a)
//! ```
//!
//! The result is `[h, dh/dq]`; `h` has the sign of `q`, and both are 0 at `q = 0`.
