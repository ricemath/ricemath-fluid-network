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

use crate::uncertain::{Law, Measured, NO_LIMIT, Output, Propagated, Uncertain, UncertainError};
use crate::uncertain::{pair_u, power_pair};

const MANNING_NAMES: [&str; 4] = ["q", "length", "diameter", "n"];
const MANNING_EXPS: [f64; 4] = [2.0, 1.0, -16.0 / 3.0, 2.0];

/// Gives the Manning loss and its slope for measured inputs, with the standard deviation of each.
///
/// Same as [`manning_loss`], with one [`Measured`] for each input in the same order. The value
/// has the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. The slope output is
/// unavailable when `q` is within 2 standard deviations of 0, where its slope has no single value.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, [`UncertainError::NoOutput`] when no
/// output is available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, manning_loss_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let [h, _] = manning_loss_u(m(0.05_f64), m(100.0), m(0.3), m(0.012)).unwrap();
/// assert_eq!(h.available().unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Use [`manning_loss_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`manning_loss`]: the plain call.
pub fn manning_loss_u<T: Float>(
    q: Measured<T>,
    length: Measured<T>,
    diameter: Measured<T>,
    n: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [q.value, length.value, diameter.value, n.value];
    let sd = [q.std_dev, length.std_dev, diameter.std_dev, n.std_dev];
    let plain = manning_loss(x[0], x[1], x[2], x[3])?;
    let law = Law {
        x: &x,
        sd: &sd,
        corr: None,
        names: MANNING_NAMES,
        lo: [NO_LIMIT, 0.0, 0.0, 0.0],
        exps: MANNING_EXPS,
        full: false,
    };
    Ok(pair_u(power_pair(plain, &law)?))
}

/// Gives the Manning loss and its slope with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`manning_loss`]. `corr` is a symmetric positive
/// semidefinite matrix with a diagonal of 1 (the identity when `None`).
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`manning_loss_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::manning_loss_propagate;
/// // Test numbers.
/// let [h, _] = manning_loss_propagate([0.05_f64, 100.0, 0.3, 0.012], [0.0; 4], None).unwrap();
/// assert_eq!(h.available().unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`manning_loss_u`].
///
/// # See also
///
/// - [`manning_loss_u`]: one measured number for each input.
pub fn manning_loss_propagate<T: Float>(
    x: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<[Output<Propagated<T, 4>>; 2], UncertainError> {
    let plain = manning_loss(x[0], x[1], x[2], x[3])?;
    let law = Law {
        x: &x,
        sd: &std_dev,
        corr,
        names: MANNING_NAMES,
        lo: [NO_LIMIT, 0.0, 0.0, 0.0],
        exps: MANNING_EXPS,
        full: true,
    };
    power_pair(plain, &law)
}
