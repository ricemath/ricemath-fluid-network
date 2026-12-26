//! The `_u` and `_propagate` forms of the functions of this module (re-exported by the module).

use super::{
    Float, HW_EXPONENT, HW_RADIUS_EXPONENT, hazen_williams_loss, hazen_williams_resistance,
};

use crate::uncertain::{Law, Measured, NO_LIMIT, Output, Propagated, Uncertain, UncertainError};
use crate::uncertain::{pair_u, power_pair, power_single};

const HW_NAMES: [&str; 4] = ["q", "length", "diameter", "c"];
const HWR_NAMES: [&str; 3] = ["length", "diameter", "c"];

const HW_EXPS: [f64; 4] = [
    HW_EXPONENT,
    1.0,
    -HW_EXPONENT * (2.0 + HW_RADIUS_EXPONENT),
    -HW_EXPONENT,
];

fn hw_resistance_core<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = hazen_williams_resistance(x[0], x[1], x[2])?;
    let law = Law {
        x: &x,
        sd: &sd,
        corr,
        names: HWR_NAMES,
        lo: [0.0; 3],
        exps: [1.0, -HW_EXPONENT * (2.0 + HW_RADIUS_EXPONENT), -HW_EXPONENT],
        full,
    };
    power_single(plain, &law)
}

/// Gives the Hazen-Williams resistance for measured inputs, with its standard deviation.
///
/// Same as [`hazen_williams_resistance`], with one [`Measured`] for each input in the same order.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, headloss::hazen_williams_resistance_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let r = hazen_williams_resistance_u(m(500.0_f64), m(0.15), m(100.0)).unwrap();
/// assert_eq!(r.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Use [`hazen_williams_resistance_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`hazen_williams_resistance`]: the plain call.
/// # References
/// - Same method as `hazen_williams_resistance`.
pub fn hazen_williams_resistance_u<T: Float>(
    length: Measured<T>,
    diameter: Measured<T>,
    c: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [length.value(), diameter.value(), c.value()];
    let sd = [length.std_dev(), diameter.std_dev(), c.std_dev()];
    let p = hw_resistance_core(x, sd, None, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the Hazen-Williams resistance with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`hazen_williams_resistance`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`hazen_williams_resistance_u`], and [`UncertainError::InvalidCorrelation`] for a bad
/// matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::headloss::hazen_williams_resistance_propagate;
/// // Test numbers.
/// let r = hazen_williams_resistance_propagate([500.0_f64, 0.15, 100.0], [0.0; 3], None).unwrap();
/// assert_eq!(r.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`hazen_williams_resistance_u`].
///
/// # See also
///
/// - [`hazen_williams_resistance_u`]: one measured number for each input.
/// # References
/// - Same method as `hazen_williams_resistance`.
pub fn hazen_williams_resistance_propagate<T: Float>(
    x: [T; 3],
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    hw_resistance_core(x, std_dev, corr, true)
}

/// Gives the Hazen-Williams loss and its slope for measured inputs, with the standard deviation
/// of each.
///
/// Same as [`hazen_williams_loss`], with one [`Measured`] for each input in the same order. The
/// value has the bits of the plain result.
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
/// use ricemath_fluid_network::{Measured, headloss::hazen_williams_loss_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let [h, _] = hazen_williams_loss_u(m(0.1_f64), m(1000.0), m(0.3), m(130.0)).unwrap();
/// assert_eq!(h.available().unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Use [`hazen_williams_loss_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`hazen_williams_loss`]: the plain call.
/// # References
/// - Same method as `hazen_williams_loss`.
pub fn hazen_williams_loss_u<T: Float>(
    q: Measured<T>,
    length: Measured<T>,
    diameter: Measured<T>,
    c: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [q.value(), length.value(), diameter.value(), c.value()];
    let sd = [
        q.std_dev(),
        length.std_dev(),
        diameter.std_dev(),
        c.std_dev(),
    ];
    let plain = hazen_williams_loss(x[0], x[1], x[2], x[3])?;
    let law = Law {
        x: &x,
        sd: &sd,
        corr: None,
        names: HW_NAMES,
        lo: [NO_LIMIT, 0.0, 0.0, 0.0],
        exps: HW_EXPS,
        full: false,
    };
    Ok(pair_u(power_pair(plain, &law)?))
}

/// Gives the Hazen-Williams loss and its slope with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`hazen_williams_loss`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`hazen_williams_loss_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::headloss::hazen_williams_loss_propagate;
/// // Test numbers.
/// let [h, _] =
///     hazen_williams_loss_propagate([0.1_f64, 1000.0, 0.3, 130.0], [0.0; 4], None).unwrap();
/// assert_eq!(h.available().unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`hazen_williams_loss_u`].
///
/// # See also
///
/// - [`hazen_williams_loss_u`]: one measured number for each input.
/// # References
/// - Same method as `hazen_williams_loss`.
pub fn hazen_williams_loss_propagate<T: Float>(
    x: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<[Output<Propagated<T, 4>>; 2], UncertainError> {
    let plain = hazen_williams_loss(x[0], x[1], x[2], x[3])?;
    let law = Law {
        x: &x,
        sd: &std_dev,
        corr,
        names: HW_NAMES,
        lo: [NO_LIMIT, 0.0, 0.0, 0.0],
        exps: HW_EXPS,
        full: true,
    };
    power_pair(plain, &law)
}
