//! The `_u` and `_propagate` forms of the functions of this module (re-exported by the module).

use super::{Float, pump_curve_one_point};

use crate::uncertain::{Measured, Output, Propagated, Uncertain, UncertainError};
use crate::uncertain::{at, combine, corr_f64, specs};

fn core<T: Float>(
    x: [T; 2],
    sd: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    full: bool,
) -> Result<[Output<Propagated<T, 2>>; 3], UncertainError> {
    let [shutoff, coefficient, exponent] = pump_curve_one_point(x[0], x[1])?;
    let s = specs(["flow", "head"], &x, &sd, [0.0, 0.0])?;
    let r = corr_f64(corr)?;
    let (q, h) = (at(&s, 0).x, at(&s, 1).x);
    let c = coefficient.to_f64();
    let grads = [[0.0, 4.0 / 3.0], [-2.0 * c / q, c / h], [0.0, 0.0]];
    let one = |k: usize, plain: T| {
        let g = grads.get(k).copied().unwrap_or([0.0; 2]);
        combine(plain, &s, &r, &[g], 0.0, "flow", full)
    };
    Ok([one(0, shutoff), one(1, coefficient), one(2, exponent)])
}

/// Gives the pump curve through one point for measured inputs, with the standard deviation of
/// each output.
///
/// Same as [`pump_curve_one_point`], with one [`Measured`] for each input in the same order.
/// The values have the bits of the plain result. The exponent is a constant, so its standard
/// deviation is 0.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. An input near 0 gives the
/// warning `near_limit`.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, pump_curve_one_point_u};
/// // Test numbers.
/// let [shutoff, _, _] = pump_curve_one_point_u(
///     Measured::new(0.05_f64, 0.001).unwrap(),
///     Measured::new(30.0, 0.5).unwrap(),
/// )
/// .unwrap();
/// assert!(shutoff.available().unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Use [`pump_curve_one_point_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`pump_curve_one_point`]: the plain call.
pub fn pump_curve_one_point_u<T: Float>(
    flow: Measured<T>,
    head: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 3], UncertainError> {
    let [a, b, c] = core(
        [flow.value, head.value],
        [flow.std_dev, head.std_dev],
        None,
        false,
    )?;
    Ok([a.into_uncertain(), b.into_uncertain(), c.into_uncertain()])
}

/// Gives the pump curve through one point with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`pump_curve_one_point`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`pump_curve_one_point_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pump_curve_one_point_propagate;
/// // Test numbers.
/// let [s, _, _] = pump_curve_one_point_propagate([0.05_f64, 30.0], [0.0, 0.5], None).unwrap();
/// assert!(s.available().unwrap().gradient[1] > 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`pump_curve_one_point_u`].
///
/// # See also
///
/// - [`pump_curve_one_point_u`]: the uncertain call.
pub fn pump_curve_one_point_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<[Output<Propagated<T, 2>>; 3], UncertainError> {
    core(x, std_dev, corr, true)
}
