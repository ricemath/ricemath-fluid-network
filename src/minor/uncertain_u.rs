//! The `_u` and `_propagate` forms of the functions of this module (re-exported by the module).

use super::{Float, minor_loss};

use crate::model::{GRAVITY, area};
use crate::uncertain::{Measured, NO_LIMIT, Output, Propagated, Uncertain, UncertainError};
use crate::uncertain::{at, combine, corr_f64, pair, pair_u, specs};

const NAMES: [&str; 3] = ["q", "diameter", "k"];

fn core<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<[Output<Propagated<T, 3>>; 2], UncertainError> {
    let [ph, pg] = minor_loss(x[0], x[1], x[2])?;
    let s = specs(NAMES, &x, &sd, [NO_LIMIT, 0.0, 0.0])?;
    let r = corr_f64(corr)?;
    let (q, d, k) = (at(&s, 0).x, at(&s, 1).x, at(&s, 2).x);
    let a = area(d);
    let v = q / a;
    let h = ph.to_f64();
    let g = pg.to_f64();
    let dh = [g, -4.0 * h / d, v * v.abs() / (2.0 * GRAVITY)];
    let dg = [
        if k == 0.0 {
            0.0
        } else if q == 0.0 {
            f64::NAN
        } else {
            k * v.signum() / (GRAVITY * a * a)
        },
        -4.0 * g / d,
        v.abs() / (GRAVITY * a),
    ];
    let near = at(&s, 0).u > 0.0 && q.abs() <= 2.0 * at(&s, 0).u;
    let out_h = if near {
        let other = [dh[0], -dh[1], -dh[2]];
        combine(ph, &s, &r, &[dh, other], 0.0, "q", full)
    } else {
        combine(ph, &s, &r, &[dh], 0.0, "q", full)
    };
    let out_g = if near && k > 0.0 {
        Output::Unavailable {
            reason: "the slope depends on the direction near q = 0",
            input: "q",
        }
    } else {
        combine(pg, &s, &r, &[dg], 0.0, "q", full)
    };
    pair(out_h, out_g)
}

/// Gives the minor loss and its slope for measured inputs, with the standard deviation of each.
///
/// Same as [`minor_loss`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result. At `q = 0` the head has a corner (warning `near_limit` on `q`);
/// the slope output is unavailable near it.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty.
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
/// use ricemath_fluid_network::{Measured, minor_loss_u};
/// // Test numbers.
/// let [h, _] = minor_loss_u(
///     Measured::new(0.05_f64, 0.001).unwrap(),
///     Measured::exact(0.2),
///     Measured::exact(1.5),
/// )
/// .unwrap();
/// assert!(h.available().unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Use [`minor_loss_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`minor_loss`]: the plain call.
/// # References
/// - Same method as `minor_loss`.
pub fn minor_loss_u<T: Float>(
    q: Measured<T>,
    diameter: Measured<T>,
    k: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [q.value(), diameter.value(), k.value()];
    let sd = [q.std_dev(), diameter.std_dev(), k.std_dev()];
    Ok(pair_u(core(x, sd, None, false)?))
}

/// Gives the minor loss and its slope with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`minor_loss`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`minor_loss_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::minor_loss_propagate;
/// // Test numbers.
/// let [h, _] = minor_loss_propagate([0.05_f64, 0.2, 1.5], [0.001, 0.0, 0.0], None).unwrap();
/// assert!(h.available().unwrap().gradient[0] > 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`minor_loss_u`].
///
/// # See also
///
/// - [`minor_loss_u`]: the uncertain call.
/// # References
/// - Same method as `minor_loss`.
pub fn minor_loss_propagate<T: Float>(
    x: [T; 3],
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<[Output<Propagated<T, 3>>; 2], UncertainError> {
    core(x, std_dev, corr, true)
}
