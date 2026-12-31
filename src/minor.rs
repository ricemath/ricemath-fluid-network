//! The minor loss of a fitting (`K v^2 / 2g`) and its derivative.
//!
//! Status: implemented. Row `MANNING-AND-MINOR-LOSS` writes this module and its test file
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

use crate::error::{Error, check_finite, check_non_negative, check_positive, values};
use crate::float::Float;
use crate::model::{GRAVITY, area};

/// Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for
/// the fitting alone.
///
/// The minor loss of a fitting and its flow derivative: `[h, dh/dq]`.
///
/// With `A = pi d^2 / 4` and `v = q/A`, `h = k v |v| / (2 g)` and
/// `dh/dq = k |v| / (g A)`. SI units: flow in m^3/s, diameter and head in m.
/// `q` must be finite, `diameter` finite and positive, and `k` finite and nonnegative.
///
/// # Usage
///
/// For fittings alone; for pipe plus fittings use [`pipe_loss`](crate::pipe_loss).
/// `q` in m^3/s (finite, either sign); `diameter` in m (> 0); `k` has no unit (>= 0).
/// `k` is a loss coefficient, not an equivalent length.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] means a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::minor_loss;
/// // Test numbers: q = A gives velocity 1; k = 2g gives head 1.
/// let [h, g] = minor_loss(core::f64::consts::PI, 2.0, 19.6133).unwrap();
/// assert!((h - 1.0).abs() < 1e-14);
/// assert!((g - 2.0 / core::f64::consts::PI).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// [`pipe_loss`](crate::law::pipe_loss) adds this loss to the loss of the pipe when the field
/// `minor_loss` of the pipe is more than 0. Call it alone only when the fitting is not part of
/// a pipe. For many values in Rust, use [`minor_loss_batch`](crate::batch::minor_loss_batch).
/// Method: the [minor losses in pipe
/// flow](https://en.wikipedia.org/wiki/Minor_losses_in_pipe_flow).
///
/// # See also
///
/// - [`pipe_loss`](crate::pipe_loss): adds this to a major loss law.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/minor.md#minor_loss`
pub fn minor_loss<T: Float>(q: T, diameter: T, k: T) -> Result<[T; 2], Error> {
    check_finite("q", q)?;
    check_positive("diameter", diameter)?;
    check_non_negative("k", k)?;
    let a = area(diameter);
    let v = q / a;
    let gravity = T::from_f64(GRAVITY);
    let h = k * (v * v.abs()) / (T::TWO * gravity);
    let g = k * v.abs() / (gravity * a);
    values([h, g])
}

mod uncertain_u;
pub use self::uncertain_u::*;

#[rustfmt::skip]
#[path = "generated/minor.rs"]
mod forms;
pub use forms::*;
