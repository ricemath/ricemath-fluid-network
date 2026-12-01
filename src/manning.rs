//! The Chezy-Manning head loss of a full circular pipe and its derivative.
//!
//! Status: planned. Row `MANNING-AND-MINOR-LOSS` writes this module and its test file
//! `tests/manning.rs`, and sets `status: implemented` in `spec/manning.yaml`. Nothing else
//! is in this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes). SI units: `q` in m^3/s, lengths in m, the Manning
//! `n` in s/m^(1/3), `h` in m.
//!
//! ```text
//! pub fn manning_loss<T: Float>(q: T, length: T, diameter: T, n: T) -> Result<[T; 2], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/manning.yaml` | `manning_loss` | `values.tsv manning_loss` |
//!
//! Input rules (checked first, in this order): `q` finite; `length`, `diameter`, `n` finite
//! and greater than 0. The error names the argument. A result that is not finite:
//! `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, function `manning`; `a = crate::model::area(d)`):
//!
//! ```text
//! The velocity form V = R^(2/3) S^(1/2) / n with R = d / 4 gives
//! h = L n^2 q |q| / (a^2 R^(4/3)) and dh/dq = 2 L n^2 |q| / (a^2 R^(4/3)):
//! s = a * powf(d / 4, 2/3); v = n * q / s
//! h = l * (v * |v|); g = 2 * l * |v| * n / s
//! ```
//!
//! The result is `[h, dh/dq]`; `h` has the sign of `q`, and both are 0 at `q = 0`.
