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
