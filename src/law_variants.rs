//! Rounded Hazen-Williams (`RHW`) and Darcy-Weisbach with Colebrook-White (`CW`) head loss.
//! Citations (locators: missing): Hazen and Williams (1905); Colebrook (1939). Both return
//! `[h, dh/dq]`, in SI units (m^3/s, m).

use crate::darcy::{colebrook_friction_factor, reynolds};
use crate::error::{Error, check_finite, check_non_negative, check_positive, values};
use crate::float::Float;
use crate::model::area;

/// Gives the head loss of a pipe by the Hazen-Williams rule in its rounded textbook form. Use
/// it when you must match a book or a tool that uses the rounded constants.
///
/// Hazen-Williams loss in the rounded form, `[h, dh/dq]`.
///
/// `h = 10.67 L |q|^1.852 / (C^1.852 d^4.87)` with the sign of `q`; `dh/dq = 1.852 |h| / |q|`.
///
/// # Usage
/// `q` in m^3/s (finite); `length`, `diameter` in m and `c` (the C factor) greater than 0.
///
/// # Errors
/// [`Error::InvalidInput`] names the bad argument; [`Error::NoValue`] for a non-finite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::law_variants::hazen_williams_loss_rhw;
/// // Test numbers.
/// assert!(hazen_williams_loss_rhw(0.1_f64, 1000.0, 0.3, 130.0).unwrap()[0] > 0.0);
/// ```
/// # How it fits
/// [`hazen_williams_loss`](crate::headloss::hazen_williams_loss) uses the exact exponents, and
/// it is the form that the other functions of this library use. The two forms differ by about
/// 0.1 percent. Method: the [Hazen-Williams
/// equation](https://en.wikipedia.org/wiki/Hazen%E2%80%93Williams_equation).
/// # See also
/// - [`crate::hazen_williams_loss`]: exact exponents.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/law_variants.md#hazen_williams_loss_rhw`
/// - Gap: textbook formula; no source was read.
pub fn hazen_williams_loss_rhw<T: Float>(
    q: T,
    length: T,
    diameter: T,
    c: T,
) -> Result<[T; 2], Error> {
    check_finite("q", q)?;
    check_positive("length", length)?;
    check_positive("diameter", diameter)?;
    check_positive("c", c)?;
    let n = T::from_f64(1.852);
    let r = T::from_f64(10.67) * length / (c.powf(n) * diameter.powf(T::from_f64(4.87)));
    let h = r * q.abs().powf(n);
    let g = n * r * q.abs().powf(n - T::ONE);
    values([if q < T::ZERO { -h } else { h }, g])
}

/// Gives the head loss of a pipe by the Darcy-Weisbach equation, with the Colebrook-White rule
/// for the friction factor in turbulent flow.
///
/// Darcy-Weisbach loss with the Colebrook-White friction factor, `[h, dh/dq]`.
///
/// `h = f (L / d) v |v| / (2 g)`, `v = q / A`, `Re = |v| d / nu`. For `Re <= 2000`,
/// `f = 64 / Re`; for `Re >= 4000`, `f` is the Colebrook-White root
/// ([`colebrook_friction_factor`]); between them `f` is the linear blend of the two ends.
///
/// # Usage
/// `q` in m^3/s; `length`, `diameter` in m, `viscosity` in m^2/s above 0; `roughness` in m, at least 0.
///
/// # Errors
/// [`Error::InvalidInput`] names the bad argument; [`Error::NoConvergence`] from the friction
/// equation; [`Error::NoValue`] for a non-finite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::law_variants::darcy_weisbach_loss_cw;
/// // Test numbers.
/// assert!(darcy_weisbach_loss_cw(0.1_f64, 500.0, 0.3, 1e-4, 1e-6).unwrap()[0] > 0.0);
/// ```
/// # How it fits
/// [`darcy_weisbach_loss`](crate::darcy::darcy_weisbach_loss) uses the Swamee-Jain formula and
/// needs no repeated steps. This function uses [`colebrook_friction_factor`]. Method: the
/// [Darcy-Weisbach equation](https://en.wikipedia.org/wiki/Darcy%E2%80%93Weisbach_equation).
/// # See also
/// - [`crate::darcy::colebrook_friction_factor`]: the friction factor.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/law_variants.md#darcy_weisbach_loss_cw`
/// - Gap: textbook formula; no source was read.
pub fn darcy_weisbach_loss_cw<T: Float>(
    q: T,
    length: T,
    diameter: T,
    roughness: T,
    viscosity: T,
) -> Result<[T; 2], Error> {
    check_finite("q", q)?;
    check_positive("length", length)?;
    check_positive("diameter", diameter)?;
    check_non_negative("roughness", roughness)?;
    check_positive("viscosity", viscosity)?;
    let re = reynolds(q, diameter, viscosity)?;
    let w = length / diameter;
    let a = area(diameter);
    let gravity = T::from_f64(9.806_65) /* standard gravity, m/s^2 */;
    let (lo, hi) = (T::from_f64(2000.0), T::from_f64(4000.0));
    if re <= lo {
        let g = T::from_f64(32.0) * viscosity * w / (gravity * diameter * a);
        return values([g * q, g]);
    }
    let rel = roughness / diameter;
    let (f, s) = if re >= hi {
        let [f, s] = colebrook_friction_factor(re, rel)?;
        (f, s)
    } else {
        let [f1, _] = colebrook_friction_factor(hi, rel)?;
        let f0 = T::from_f64(64.0) / lo;
        let s = (f1 - f0) / (hi - lo);
        (f0 + s * (re - lo), s)
    };
    let v = q / a;
    let h = f * w * (v * v.abs()) / (T::TWO * gravity);
    let g = w * v.abs() / (T::TWO * gravity * a) * (T::TWO * f + re * s);
    values([h, g])
}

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
/// # References
/// - Same method as `hazen_williams_loss_rhw`.
pub fn hazen_williams_loss_rhw_u<T: Float>(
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
/// # References
/// - Same method as `hazen_williams_loss_rhw`.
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

/// Gives the Darcy-Weisbach loss with the Colebrook factor, and its slope for measured inputs, with the standard deviation of each output.
///
/// Same as [`darcy_weisbach_loss_cw`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. Near a place where the
/// formula changes, the result has the `near_limit` warning, or an output is unavailable when
/// its value jumps there.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, [`UncertainError::NoOutput`] when no output is available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, law_variants::darcy_weisbach_loss_cw_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let v = [0.1_f64, 500.0, 0.3, 1e-4, 1e-6];
/// let [a, _] = darcy_weisbach_loss_cw_u(m(v[0]), m(v[1]), m(v[2]), m(v[3]), m(v[4])).unwrap();
/// assert!(a.is_available());
/// ```
///
/// # How it fits
///
/// Use [`darcy_weisbach_loss_cw_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`darcy_weisbach_loss_cw`]: the plain call.
/// # References
/// - Same method as `darcy_weisbach_loss_cw`.
pub fn darcy_weisbach_loss_cw_u<T: Float>(
    q: Measured<T>,
    length: Measured<T>,
    diameter: Measured<T>,
    roughness: Measured<T>,
    viscosity: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [
        q.value(),
        length.value(),
        diameter.value(),
        roughness.value(),
        viscosity.value(),
    ];
    let sd = [
        q.std_dev(),
        length.std_dev(),
        diameter.std_dev(),
        roughness.std_dev(),
        viscosity.std_dev(),
    ];
    let plain = darcy_weisbach_loss_cw(x[0], x[1], x[2], x[3], x[4])?;
    Ok(pair_u(crate::uncertain_friction::loss(
        plain, x, sd, None, true, 9.806_65, false,
    )?))
}

/// Gives the Darcy-Weisbach loss with the Colebrook factor, and its slope with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`darcy_weisbach_loss_cw`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`darcy_weisbach_loss_cw_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::law_variants::darcy_weisbach_loss_cw_propagate;
/// // Test numbers.
/// let [a, _] = darcy_weisbach_loss_cw_propagate([0.1_f64, 500.0, 0.3, 1e-4, 1e-6], [0.0; 5], None).unwrap();
/// assert_eq!(a.available().unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`darcy_weisbach_loss_cw_u`].
///
/// # See also
///
/// - [`darcy_weisbach_loss_cw_u`]: one measured number for each input.
/// # References
/// - Same method as `darcy_weisbach_loss_cw`.
pub fn darcy_weisbach_loss_cw_propagate<T: Float>(
    x: [T; 5],
    std_dev: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
) -> Result<[Output<Propagated<T, 5>>; 2], UncertainError> {
    let plain = darcy_weisbach_loss_cw(x[0], x[1], x[2], x[3], x[4])?;
    let sd = std_dev;
    crate::uncertain_friction::loss(plain, x, sd, corr, true, 9.806_65, true)
}

#[rustfmt::skip]
#[path = "generated/law_variants.rs"]
mod forms;
pub use forms::*;
