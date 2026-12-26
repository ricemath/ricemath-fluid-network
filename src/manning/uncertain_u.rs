//! The `_u` and `_propagate` forms of the functions of this module (re-exported by the module).

use super::{Float, manning_loss};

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
/// # References
/// - Same method as `manning_loss`.
pub fn manning_loss_u<T: Float>(
    q: Measured<T>,
    length: Measured<T>,
    diameter: Measured<T>,
    n: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [q.value(), length.value(), diameter.value(), n.value()];
    let sd = [
        q.std_dev(),
        length.std_dev(),
        diameter.std_dev(),
        n.std_dev(),
    ];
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
/// # References
/// - Same method as `manning_loss`.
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
