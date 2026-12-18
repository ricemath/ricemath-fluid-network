//! Two more head loss laws for a solve: the rounded Hazen-Williams form (method `RHW`) and the
//! Darcy-Weisbach loss with the Colebrook-White friction factor (method `CW`).
//!
//! Citations (read value `none` for both; locators: missing): Hazen and Williams (1905) for
//! the empirical law; Colebrook (1939) and White for the implicit friction equation. The code
//! follows the formulas as recalled; the exact-exponent form is in [`crate::headloss`].
//!
//! Both functions return `[h, dh/dq]` like [`crate::hazen_williams_loss`], in SI units
//! (m^3/s, m), and carry no design rule.

use crate::darcy::{colebrook_friction_factor, reynolds};
use crate::error::{Error, check_finite, check_non_negative, check_positive, values};
use crate::float::Float;
use crate::model::area;

/// Standard gravity in m/s^2 (exact definition).
const GRAVITY: f64 = 9.806_65;

/// Hazen-Williams loss in the rounded form, `[h, dh/dq]`.
///
/// `h = 10.67 L |q|^1.852 / (C^1.852 d^4.87)` with the sign of `q`, and
/// `dh/dq = 1.852 |h| / |q|` (0 at `q = 0`). It differs from
/// [`crate::hazen_williams_loss`] (exact exponents) by about 0.1 percent.
///
/// # Usage
///
/// When a result must match a published rounded form. `q` in m^3/s (finite); `length` and
/// `diameter` in m, `c` the Hazen-Williams C; all three finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `q`, `length`, `diameter` or `c` (in that order);
/// [`Error::NoValue`] for a result that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::law_variants::hazen_williams_loss_rhw;
/// // Test numbers.
/// let [h, g] = hazen_williams_loss_rhw(0.1_f64, 1000.0, 0.3, 130.0).unwrap();
/// assert!(h > 0.0 && g > 0.0);
/// ```
///
/// # See also
///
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

/// Darcy-Weisbach loss with the Colebrook-White friction factor, `[h, dh/dq]`.
///
/// `h = f (L / d) v |v| / (2 g)`, `v = q / A`, `Re = |v| d / nu`. For `Re <= 2000`,
/// `f = 64 / Re`; for `Re >= 4000`, `f` is the Colebrook-White root
/// ([`colebrook_friction_factor`]); between them `f` is the cubic Hermite blend of the two
/// ends (value and slope in `Re`).
///
/// # Usage
///
/// `q` in m^3/s (finite); `length`, `diameter` in m and `viscosity` in m^2/s greater than 0;
/// `roughness` in m, finite, not less than 0, with `roughness / diameter` not above 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `q`, `length`, `diameter`, `roughness` or `viscosity`;
/// [`Error::NoConvergence`] from the friction equation; [`Error::NoValue`] for a result that
/// is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::law_variants::darcy_weisbach_loss_cw;
/// // Test numbers.
/// let [h, g] = darcy_weisbach_loss_cw(0.1_f64, 500.0, 0.3, 1e-4, 1e-6).unwrap();
/// assert!(h > 0.0 && g > 0.0);
/// ```
///
/// # See also
///
/// - [`crate::darcy_weisbach_loss`]: the Swamee-Jain form used by the solver.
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
    let gravity = T::from_f64(GRAVITY);
    let lo = T::from_f64(2000.0);
    let hi = T::from_f64(4000.0);
    if re <= lo {
        let g = T::from_f64(32.0) * viscosity * w / (gravity * diameter * a);
        return values([g * q, g]);
    }
    let rel = roughness / diameter;
    let (f, s) = if re >= hi {
        let [f, s] = colebrook_friction_factor(re, rel)?;
        (f, s)
    } else {
        let [f1, s1] = colebrook_friction_factor(hi, rel)?;
        let f0 = T::from_f64(64.0) / lo;
        let s0 = -(f0 / lo);
        let width = hi - lo;
        let t = (re - lo) / width;
        let t2 = t * t;
        let t3 = t2 * t;
        let h00 = T::TWO * t3 - T::from_f64(3.0) * t2 + T::ONE;
        let h10 = t3 - T::TWO * t2 + t;
        let h01 = T::from_f64(3.0) * t2 - T::TWO * t3;
        let h11 = t3 - t2;
        let f = h00 * f0 + h10 * width * s0 + h01 * f1 + h11 * width * s1;
        let d00 = T::from_f64(6.0) * (t2 - t);
        let d10 = T::from_f64(3.0) * t2 - T::from_f64(4.0) * t + T::ONE;
        let d01 = -d00;
        let d11 = T::from_f64(3.0) * t2 - T::TWO * t;
        let s = (d00 * f0 + d01 * f1) / width + d10 * s0 + d11 * s1;
        (f, s)
    };
    let v = q / a;
    let h = f * w * (v * v.abs()) / (T::TWO * gravity);
    let g = w * v.abs() / (T::TWO * gravity * a) * (T::TWO * f + re * s);
    values([h, g])
}
