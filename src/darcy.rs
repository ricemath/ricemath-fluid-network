//! The Darcy-Weisbach head loss: the Reynolds number, the friction factor (laminar, a cubic
//! transition, Swamee-Jain turbulent) and the head loss of a pipe with its derivative.
//!
//! Status: implemented. Row `DARCY-WEISBACH` provides this module and its test file
//! `tests/darcy.rs`, with `status: implemented` in `spec/darcy.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes). SI units: `q` in m^3/s, lengths in m, the
//! kinematic viscosity `viscosity` in m^2/s, `h` in m.
//!
//! ```text
//! pub fn reynolds<T: Float>(q: T, diameter: T, viscosity: T) -> Result<T, Error>
//! pub fn darcy_friction_factor<T: Float>(re: T, rel_roughness: T) -> Result<T, Error>
//! pub fn darcy_weisbach_loss<T: Float>(q: T, length: T, diameter: T, roughness: T,
//!     viscosity: T) -> Result<[T; 2], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/darcy.yaml` | `reynolds`, `darcy_friction_factor`, `darcy_weisbach_loss` | `values.tsv reynolds`, `darcy_friction_factor`, `darcy_weisbach_loss` |
//!
//! Input rules (checked first, in the order of the signature): `q` finite; `diameter`,
//! `length`, `viscosity`, `re` finite and greater than 0; `roughness` (the absolute
//! roughness, m) and `rel_roughness` (roughness / diameter) finite and not less than 0. The
//! error names the argument. A result that is not finite: `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `reynolds`, `friction`, `darcy_weisbach`;
//! `a = crate::model::area(d)`, `G = crate::model::GRAVITY`):
//!
//! ```text
//! reynolds: v = |q| / a; re = v * d / viscosity
//! friction (f and its slope s = df/dRe):
//!   re <= 2000: f = 64 / re; s = -(f / re)
//!   re >= 4000 (Swamee-Jain): y = rel / 3.7 + 5.74 / powf(re, 0.9); l = log10(y);
//!     f = 0.25 / (l * l); s = 2.583 * powf(re, -1.9) / (l * l * l * y * LN_10)
//!   else (cubic Hermite in x = (re - 2000) / 2000 between f0 = 0.032, m0 = -0.032 and the
//!     Swamee-Jain f1, s1 at 4000 with m1 = s1 * 2000; x2 = x * x, x3 = x2 * x):
//!     f = (2 x3 - 3 x2 + 1) f0 + (x3 - 2 x2 + x) m0 + (3 x2 - 2 x3) f1 + (x3 - x2) m1
//!     s = ((6 x2 - 6 x) f0 + (3 x2 - 4 x + 1) m0 + (6 x - 6 x2) f1 + (3 x2 - 2 x) m1) / 2000
//! darcy_weisbach_loss: re = reynolds(q, d, viscosity); w = l / d;
//!   re <= 2000 (Hagen-Poiseuille, also at q = 0): g = 32 * viscosity * w / (G * d * a);
//!     h = g * q
//!   else: (f, s) = friction(re, roughness / d); v = q / a;
//!     h = f * w * (v * |v|) / (2 * G); g = w * |v| / (2 * G * a) * (2 * f + re * s)
//! ```
//!
//! The result of `darcy_weisbach_loss` is `[h, dh/dq]`; `h` has the sign of `q`.

use crate::error::{Error, check_finite, check_non_negative, check_positive, values};
use crate::float::Float;
use crate::model::{GRAVITY, area};

/// The Reynolds number `Re = (|q| / A) d / viscosity`, with `A = pi d^2 / 4`.
///
/// SI units: `q` in m^3/s, `diameter` in m, `viscosity` in m^2/s.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `q`, or nonpositive or nonfinite `diameter`
/// or `viscosity`, checked in argument order. [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::reynolds;
/// assert_eq!(reynolds(0.0_f64, 0.2, 1e-6).unwrap().to_bits(), 0);
/// ```
pub fn reynolds<T: Float>(q: T, diameter: T, viscosity: T) -> Result<T, Error> {
    check_finite("q", q)?;
    check_positive("diameter", diameter)?;
    check_positive("viscosity", viscosity)?;
    let v = q.abs() / area(diameter);
    let [re] = values([v * diameter / viscosity])?;
    Ok(re)
}

/// Swamee-Jain friction and its derivative with respect to the Reynolds number.
fn turbulent<T: Float>(re: T, rel: T) -> (T, T) {
    let y = rel / T::from_f64(3.7) + T::from_f64(5.74) / re.powf(T::from_f64(0.9));
    let l = y.log10();
    let f = T::from_f64(0.25) / (l * l);
    let s = T::from_f64(2.583) * re.powf(T::from_f64(-1.9))
        / (l * l * l * y * T::from_f64(core::f64::consts::LN_10));
    (f, s)
}

/// Friction and its exact derivative, including the Hermite transition.
fn friction<T: Float>(re: T, rel: T) -> (T, T) {
    let knot = T::from_f64(2000.0);
    if re <= knot {
        let f = T::from_f64(64.0) / re;
        return (f, -(f / re));
    }
    if re >= T::from_f64(4000.0) {
        return turbulent(re, rel);
    }
    let (f1, s1) = turbulent(T::from_f64(4000.0), rel);
    let f0 = T::from_f64(0.032);
    let m0 = -f0;
    let m1 = s1 * knot;
    let x = (re - knot) / knot;
    let x2 = x * x;
    let x3 = x2 * x;
    let three = T::from_f64(3.0);
    let four = T::from_f64(4.0);
    let six = T::from_f64(6.0);
    let f = (T::TWO * x3 - three * x2 + T::ONE) * f0
        + (x3 - T::TWO * x2 + x) * m0
        + (three * x2 - T::TWO * x3) * f1
        + (x3 - x2) * m1;
    let s = ((six * x2 - six * x) * f0
        + (three * x2 - four * x + T::ONE) * m0
        + (six * x - six * x2) * f1
        + (three * x2 - T::TWO * x) * m1)
        / knot;
    (f, s)
}

/// The Darcy friction factor: `64/Re` through 2000, Swamee-Jain from 4000,
/// and the cubic Hermite transition defined in the module documentation between them.
/// Swamee-Jain is `0.25 / log10(rel_roughness / 3.7 + 5.74 / Re^0.9)^2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonpositive or nonfinite `re`, then negative or
/// nonfinite `rel_roughness`. [`Error::NoValue`] for a nonfinite friction factor.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::darcy_friction_factor;
/// assert_eq!(darcy_friction_factor(64.0_f64, 0.0).unwrap().to_bits(), 1.0_f64.to_bits());
/// ```
pub fn darcy_friction_factor<T: Float>(re: T, rel_roughness: T) -> Result<T, Error> {
    check_positive("re", re)?;
    check_non_negative("rel_roughness", rel_roughness)?;
    let (f, _) = friction(re, rel_roughness);
    let [f] = values([f])?;
    Ok(f)
}

/// The Darcy-Weisbach head loss and derivative `[h, dh/dq]` in SI units.
///
/// Through Re 2000, `h = 128 viscosity length q / (g pi diameter^4)`.
/// Above it, `h = f (length / diameter) v |v| / (2 g)` and
/// `dh/dq = (length / diameter) |v| (2 f + Re df/dRe) / (2 g A)`.
/// Here `v = q / A`, and `f` follows [`darcy_friction_factor`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `q`; nonpositive or nonfinite `length`
/// or `diameter`; negative or nonfinite `roughness`; nonpositive or nonfinite
/// `viscosity`, checked in argument order. [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::darcy_weisbach_loss;
/// let [h, slope] = darcy_weisbach_loss(0.0_f64, 80.0, 0.2, 1e-4, 1e-6).unwrap();
/// assert_eq!(h.to_bits(), 0);
/// assert!(slope > 0.0);
/// ```
pub fn darcy_weisbach_loss<T: Float>(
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
    if re <= T::from_f64(2000.0) {
        let g = T::from_f64(32.0) * viscosity * w / (gravity * diameter * a);
        return values([g * q, g]);
    }
    let (f, s) = friction(re, roughness / diameter);
    let v = q / a;
    let h = f * w * (v * v.abs()) / (T::TWO * gravity);
    let g = w * v.abs() / (T::TWO * gravity * a) * (T::TWO * f + re * s);
    values([h, g])
}
