
use crate::uncertain::{Law, Measured, NO_LIMIT, Output, Propagated, Uncertain, UncertainError};
use crate::uncertain::{pair_u, power_pair};

const RHW_NAMES: [&str; 4] = ["q", "length", "diameter", "c"];
const RHW_EXPS: [f64; 4] = [1.852, 1.0, -4.87, -1.852];

/// Gives the Hazen-Williams loss (the form with 10.67) and its slope for measured inputs, with
/// the standard deviation of each.
///
/// Same as [`hazen_williams_loss_rhw`], with one [`Measured`] for each input in the same order.
/// The value has the bits of the plain result.
///
/// # Usage
///
/// The slope output is unavailable when `q` is within 2 standard deviations of 0, where its
/// slope has no single value.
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
/// use ricemath_fluid_network::{Measured, law_variants::hazen_williams_loss_rhw_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let [h, _] = hazen_williams_loss_rhw_u(m(0.1_f64), m(1000.0), m(0.3), m(130.0)).unwrap();
/// assert_eq!(h.available().unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Use [`hazen_williams_loss_rhw_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`hazen_williams_loss_rhw`]: the plain call.
pub fn hazen_williams_loss_rhw_u<T: Float>(
    q: Measured<T>,
    length: Measured<T>,
    diameter: Measured<T>,
    c: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [q.value, length.value, diameter.value, c.value];
    let sd = [q.std_dev, length.std_dev, diameter.std_dev, c.std_dev];
    let plain = hazen_williams_loss_rhw(x[0], x[1], x[2], x[3])?;
    let law = Law {
        x: &x,
        sd: &sd,
        corr: None,
        names: RHW_NAMES,
        lo: [NO_LIMIT, 0.0, 0.0, 0.0],
        exps: RHW_EXPS,
        full: false,
    };
    Ok(pair_u(power_pair(plain, &law)?))
}

/// Gives the Hazen-Williams loss (the form with 10.67) and its slope with the full gradient and
/// a correlation matrix.
///
/// The arrays are in the order of [`hazen_williams_loss_rhw`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`hazen_williams_loss_rhw_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::law_variants::hazen_williams_loss_rhw_propagate;
/// // Test numbers.
/// let [h, _] =
///     hazen_williams_loss_rhw_propagate([0.1_f64, 1000.0, 0.3, 130.0], [0.0; 4], None).unwrap();
/// assert_eq!(h.available().unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`hazen_williams_loss_rhw_u`].
///
/// # See also
///
/// - [`hazen_williams_loss_rhw_u`]: one measured number for each input.
pub fn hazen_williams_loss_rhw_propagate<T: Float>(
    x: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<[Output<Propagated<T, 4>>; 2], UncertainError> {
    let plain = hazen_williams_loss_rhw(x[0], x[1], x[2], x[3])?;
    let law = Law {
        x: &x,
        sd: &std_dev,
        corr,
        names: RHW_NAMES,
        lo: [NO_LIMIT, 0.0, 0.0, 0.0],
        exps: RHW_EXPS,
        full: true,
    };
    power_pair(plain, &law)
}
