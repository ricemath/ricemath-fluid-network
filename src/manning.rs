//! The Chezy-Manning head loss of a full circular pipe and its derivative.
//!
//! Status: implemented. Row `MANNING-AND-MINOR-LOSS` writes this module and its test file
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

use crate::error::{Error, check_finite, check_positive, values};
use crate::float::Float;
use crate::model::area;

/// Tells you how much head the water loses in a full pipe, when you know the Manning roughness
/// number n of the pipe wall.
///
/// The full-pipe Manning loss and its flow derivative: `[h, dh/dq]`.
///
/// `h = L n^2 q |q| / (A^2 R^(4/3))`, with `A = pi d^2 / 4` and `R = d/4`;
/// `dh/dq = 2 L n^2 |q| / (A^2 R^(4/3))`. SI units: flow in m^3/s,
/// lengths and head in m, and `n` in s/m^(1/3).
/// `q` must be finite; `length`, `diameter` and `n` must be finite and positive.
///
/// # Usage
///
/// For a Manning n; with viscosity use [`darcy_weisbach_loss`](crate::darcy_weisbach_loss).
/// `q` in m^3/s (finite, either sign); `length`, `diameter` in m and `n` in s/m^(1/3): > 0.
/// Do not pass a Hazen-Williams C as `n`. No minor loss: see [`pipe_loss`](crate::pipe_loss).
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] means a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::manning_loss;
/// // Test numbers: a 4 m diameter gives R = 1, and q = A gives velocity 1.
/// let [h, g] = manning_loss(4.0 * core::f64::consts::PI, 2.0, 4.0, 1.0).unwrap();
/// assert!((h - 2.0).abs() < 1e-14);
/// assert!((g - 1.0 / core::f64::consts::PI).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// It is the alternative to [`hazen_williams_loss`](crate::headloss::hazen_williams_loss) and
/// [`darcy_weisbach_loss`](crate::darcy::darcy_weisbach_loss). Use
/// [`pipe_loss`](crate::law::pipe_loss) with `Law::ChezyManning` to add the fittings. Method:
/// the [Manning formula](https://en.wikipedia.org/wiki/Manning_formula).
///
/// # See also
///
/// - [`hazen_williams_loss`](crate::hazen_williams_loss): C value law.
/// - [`darcy_weisbach_loss`](crate::darcy_weisbach_loss): viscosity-based law.
/// - [`pipe_loss`](crate::pipe_loss): any law plus minor loss.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/manning.md#manning_loss`
pub fn manning_loss<T: Float>(q: T, length: T, diameter: T, n: T) -> Result<[T; 2], Error> {
    check_finite("q", q)?;
    check_positive("length", length)?;
    check_positive("diameter", diameter)?;
    check_positive("n", n)?;
    let s = area(diameter) * (diameter / T::from_f64(4.0)).powf(T::from_f64(2.0 / 3.0));
    let v = n * q / s;
    let h = length * (v * v.abs());
    let g = T::TWO * length * v.abs() * n / s;
    values([h, g])
}
mod uncertain_u;
pub use self::uncertain_u::*;

#[rustfmt::skip]
#[path = "generated/manning.rs"]
mod forms;
pub use forms::*;
