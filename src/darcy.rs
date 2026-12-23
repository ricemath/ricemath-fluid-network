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

use crate::error::{Error, check_finite, check_non_negative, check_positive, invalid, values};
use crate::float::Float;
use crate::model::{GRAVITY, area};

/// Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth
/// flow. A large value means turbulent flow.
///
/// The Reynolds number `Re = (|q| / A) d / viscosity`, with `A = pi d^2 / 4`.
///
/// SI units: `q` in m^3/s, `diameter` in m, `viscosity` in m^2/s.
///
/// # Usage
///
/// To find the flow regime of a full pipe, for example before [`darcy_friction_factor`].
/// `q` in m^3/s (finite, either sign); `diameter` in m and `viscosity` in m^2/s (finite, > 0).
/// Do not pass dynamic viscosity (Pa s) or a diameter in mm.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `q`, or nonpositive or nonfinite `diameter`
/// or `viscosity`, checked in argument order. [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::reynolds;
/// // Test numbers: velocity 1 m/s in a 0.2 m pipe.
/// let re = reynolds(0.01 * core::f64::consts::PI, 0.2, 1e-6).unwrap();
/// assert!((re - 200_000.0).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// Give the result to [`darcy_friction_factor`] as `re`. [`darcy_weisbach_loss`] finds the
/// number itself. For many values at once in Rust, use
/// [`reynolds_batch`](crate::batch::reynolds_batch). Method: the [Reynolds
/// number](https://en.wikipedia.org/wiki/Reynolds_number).
///
/// # See also
///
/// - [`darcy_friction_factor`]: takes this number as `re`.
/// - [`darcy_weisbach_loss`]: computes it itself.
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

/// Tells you how much the pipe wall resists the flow. You need it when you want the friction
/// factor alone, before you compute a loss.
///
/// The Darcy friction factor: `64/Re` through 2000, Swamee-Jain from 4000,
/// and the cubic Hermite transition defined in the module documentation between them.
/// Swamee-Jain is `0.25 / log10(rel_roughness / 3.7 + 5.74 / Re^0.9)^2`.
///
/// # Usage
///
/// For the factor alone; for a head loss use [`darcy_weisbach_loss`].
/// `re` is finite and > 0; `rel_roughness` (roughness / diameter) is finite and >= 0.
/// Do not pass the absolute roughness in m. This is the Darcy factor, not the Fanning factor.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonpositive or nonfinite `re`, then negative or
/// nonfinite `rel_roughness`. [`Error::NoValue`] for a nonfinite friction factor.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy_friction_factor;
/// // Laminar range: f = 64 / Re.
/// let f = darcy_friction_factor(1000.0_f64, 0.0).unwrap();
/// assert!((f - 0.064).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Find `re` with [`reynolds`] first. Then use the factor in [`darcy_weisbach_loss`], which
/// does both steps for you. Method: the [Swamee-Jain equation, in the article on friction
/// factor formulas](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`reynolds`]: gives `re` from a flow.
/// - [`darcy_weisbach_loss`]: applies the factor to a pipe.
pub fn darcy_friction_factor<T: Float>(re: T, rel_roughness: T) -> Result<T, Error> {
    check_positive("re", re)?;
    check_non_negative("rel_roughness", rel_roughness)?;
    let (f, _) = friction(re, rel_roughness);
    let [f] = values([f])?;
    Ok(f)
}

/// Tells you how much head the water loses in a pipe, when you know the wall roughness in m and
/// the viscosity of the water. Use it when the water is not cold clean water, or when the flow
/// is very slow.
///
/// The Darcy-Weisbach head loss and derivative `[h, dh/dq]` in SI units.
///
/// Through Re 2000, `h = 128 viscosity length q / (g pi diameter^4)`.
/// Above it, `h = f (length / diameter) v |v| / (2 g)` and
/// `dh/dq = (length / diameter) |v| (2 f + Re df/dRe) / (2 g A)`.
/// Here `v = q / A`, and `f` follows [`darcy_friction_factor`].
///
/// # Usage
///
/// When viscosity matters. No minor loss: for that see [`pipe_loss`](crate::pipe_loss).
/// `q` in m^3/s (finite, either sign); `length`, `diameter` in m (> 0); `viscosity` in m^2/s (> 0).
/// `roughness` is absolute, in m (>= 0): not relative, not in mm.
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
/// use ricemath_fluid_network::darcy_weisbach_loss;
/// // Test numbers: laminar flow, so the loss is linear in q.
/// let [h, g] = darcy_weisbach_loss(1e-5_f64, 80.0, 0.2, 1e-4, 1e-6).unwrap();
/// assert!(h > 0.0 && (h - g * 1e-5).abs() <= 1e-12 * h);
/// ```
///
/// # How it fits
///
/// It calls [`reynolds`] and [`darcy_friction_factor`] inside. It is the alternative to
/// [`hazen_williams_loss`](crate::headloss::hazen_williams_loss) and
/// [`manning_loss`](crate::manning::manning_loss). [`pipe_loss`](crate::law::pipe_loss) adds
/// the fittings. Method: the [Darcy-Weisbach
/// equation](https://en.wikipedia.org/wiki/Darcy%E2%80%93Weisbach_equation).
///
/// # See also
///
/// - [`hazen_williams_loss`](crate::hazen_williams_loss): empirical law with a C value.
/// - [`manning_loss`](crate::manning_loss): law with a Manning n.
/// - [`darcy_friction_factor`]: the factor alone.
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

/// Gives the Darcy friction factor for turbulent flow by the Colebrook-White equation, and how
/// fast it changes with the Reynolds number. Use it when you want the exact turbulent factor
/// and not a formula that approximates it.
///
/// Colebrook-White friction and slope `[f, df/dRe]`, using Newton on `y = 1/sqrt(f)`.
/// Solves `y + a ln(A + B y) = 0`: `A = rel/3.7`, `B = 2.51/Re`, `a = 2/ln(10)`.
/// Starts from Swamee-Jain; implicit slope is `-2 a B / (y^2 Re (A + B y + a B))`.
/// # Usage
/// `re` is finite and >= 4000; relative roughness is finite in [0, 1].
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument, in signature order.
/// [`Error::NoConvergence`] after 30 steps or a nonpositive `A + B y`;
/// [`Error::NoValue`] for nonfinite results.
/// # Examples
/// ```
/// use ricemath_fluid_network::darcy::colebrook_friction_factor;
/// let [f, slope] = colebrook_friction_factor(1e5_f64, 0.0).unwrap();
/// assert!(f > 0.017 && f < 0.019 && slope < 0.0);
/// ```
/// # How it fits
/// [`darcy_friction_factor`] gives a direct formula (Swamee-Jain) that needs no repeated steps.
/// [`darcy_weisbach_loss_cw`](crate::law_variants::darcy_weisbach_loss_cw) uses this function
/// for the loss of a pipe. Method: the [Colebrook
/// equation](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
/// # See also
/// [`darcy_friction_factor`] for Swamee-Jain; [`darcy_weisbach_loss`] for pipe loss.
pub fn colebrook_friction_factor<T: Float>(re: T, rel_roughness: T) -> Result<[T; 2], Error> {
    if !(re.is_finite() && re >= T::from_f64(4000.0)) {
        return Err(invalid("re", "must be finite and at least 4000"));
    }
    if !(rel_roughness.is_finite() && rel_roughness >= T::ZERO && rel_roughness <= T::ONE) {
        return Err(invalid("rel_roughness", "must be finite and in [0, 1]"));
    }
    let a_coef = rel_roughness / T::from_f64(3.7);
    let b_coef = T::from_f64(2.51) / re;
    let a = T::TWO / T::from_f64(core::f64::consts::LN_10);
    let (f0, _) = turbulent(re, rel_roughness);
    let mut y = T::ONE / f0.sqrt();
    let limit = T::from_f64(8.0) * T::EPSILON;
    let mut done = false;
    for _ in 0..30 {
        let w = a_coef + b_coef * y;
        if w.partial_cmp(&T::ZERO) != Some(core::cmp::Ordering::Greater) {
            break;
        }
        let step = (y + a * w.ln()) / (T::ONE + a * b_coef / w);
        y = y - step;
        if step.abs() <= limit * y.abs() {
            done = true;
            break;
        }
    }
    let w = a_coef + b_coef * y;
    if !done || w.partial_cmp(&T::ZERO) != Some(core::cmp::Ordering::Greater) || y <= T::ZERO {
        return Err(Error::NoConvergence { iterations: 30 });
    }
    let f = T::ONE / (y * y);
    let s = -(T::TWO * a * b_coef) / (y * y * re * (w + a * b_coef));
    values([f, s])
}

/// Gives the Darcy friction factor for any flow, smooth, in transition or turbulent, with one
/// formula. Use it when you want one rule over the whole range of the Reynolds number.
///
/// Churchill (1977) Darcy friction factor over all flow regimes.
/// Uses `A = a^16`, `B = b^16`, `a = 2.457 ln(1/((7/Re)^0.9 + 0.27 rel))`,
/// `b = 37530/Re`, and `f = 8 ((8/Re)^12 + (A+B)^(-3/2))^(1/12)`.
/// Powers of sixteen and the final sum are evaluated with logarithmic scaling.
/// # Usage
/// `re` is finite and positive; relative roughness is finite in [0, 1].
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] indicates a nonfinite result.
/// # Examples
/// ```
/// use ricemath_fluid_network::darcy::churchill_friction_factor;
/// assert!((churchill_friction_factor(100.0_f64, 0.0).unwrap() - 0.64).abs() < 1e-12);
/// ```
/// # How it fits
/// [`darcy_friction_factor`] uses separate rules for each range. [`haaland_friction_factor`]
/// and [`colebrook_friction_factor`] are for turbulent flow. Method: the [Darcy friction factor
/// formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
/// # See also
/// [`haaland_friction_factor`], [`colebrook_friction_factor`].
pub fn churchill_friction_factor<T: Float>(re: T, rel_roughness: T) -> Result<T, Error> {
    explicit_inputs(re, rel_roughness)?;
    let w = (T::from_f64(7.0) / re).powf(T::from_f64(0.9)) + T::from_f64(0.27) * rel_roughness;
    let a = (T::from_f64(2.457) * (T::ONE / w).ln()).abs();
    let b = T::from_f64(37530.0) / re;
    let (m, s) = if a > b { (a, b) } else { (b, a) };
    let v =
        -T::from_f64(24.0) * m.ln() - T::from_f64(1.5) * (s / m).powf(T::from_f64(16.0)).ln_1p();
    let u = T::from_f64(12.0) * (T::from_f64(8.0).ln() - re.ln());
    let (h, l) = if u > v { (u, v) } else { (v, u) };
    let [f] = values([T::from_f64(8.0) * ((h + (l - h).exp().ln_1p()) / T::from_f64(12.0)).exp()])?;
    Ok(f)
}
/// Gives the Darcy friction factor for turbulent flow with one short formula. Use it for a
/// quick estimate when the flow is turbulent.
///
/// Haaland (1983) explicit turbulent Darcy friction factor.
/// `t = -1.8 log10((rel/3.7)^1.11 + 6.9/Re)`; `f = 1/(t*t)` for `t > 0`.
/// # Usage
/// `re` is finite and positive; relative roughness is finite in [0, 1].
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] for `t <= 0` or a nonfinite result.
/// # Examples
/// ```
/// use ricemath_fluid_network::darcy::haaland_friction_factor;
/// assert!(haaland_friction_factor(1e5_f32, 1e-4).unwrap() > 0.0);
/// ```
/// # How it fits
/// [`colebrook_friction_factor`] is the exact turbulent rule. [`churchill_friction_factor`]
/// covers all ranges of flow. Method: the [Darcy friction factor
/// formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
/// # See also
/// [`churchill_friction_factor`], [`colebrook_friction_factor`].
pub fn haaland_friction_factor<T: Float>(re: T, rel_roughness: T) -> Result<T, Error> {
    explicit_inputs(re, rel_roughness)?;
    let t = -T::from_f64(1.8)
        * ((rel_roughness / T::from_f64(3.7)).powf(T::from_f64(1.11)) + T::from_f64(6.9) / re)
            .log10();
    if t <= T::ZERO {
        return Err(Error::NoValue {
            reason: "Haaland inverse square root must be positive",
        });
    }
    let [f] = values([T::ONE / (t * t)])?;
    Ok(f)
}
/// Validate explicit-law arguments in signature order.
fn explicit_inputs<T: Float>(re: T, rel: T) -> Result<(), Error> {
    check_positive("re", re)?;
    if !(rel.is_finite() && rel >= T::ZERO && rel <= T::ONE) {
        return Err(invalid("rel_roughness", "must be finite and in [0, 1]"));
    }
    Ok(())
}

use crate::uncertain::{Measured, Output, Propagated, Uncertain, UncertainError, pair_u};

/// Gives the Reynolds number for measured inputs, with the standard deviation of each output.
///
/// Same as [`reynolds`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. Near a place where the
/// formula changes, the result has the near_limit warning, or an output is unavailable when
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
/// use ricemath_fluid_network::{Measured, darcy::reynolds_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let v = [0.05_f64, 0.2, 1e-6];
/// let u = reynolds_u(m(v[0]), m(v[1]), m(v[2])).unwrap();
/// assert_eq!(u.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Use [`reynolds_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`reynolds`]: the plain call.
pub fn reynolds_u<T: Float>(
    q: Measured<T>,
    diameter: Measured<T>,
    viscosity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [q.value, diameter.value, viscosity.value];
    let sd = [q.std_dev, diameter.std_dev, viscosity.std_dev];
    let plain = reynolds(x[0], x[1], x[2])?;
    let p = crate::uncertain_friction::reynolds(plain, x, sd, None, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the Reynolds number with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`reynolds`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`reynolds_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::reynolds_propagate;
/// // Test numbers.
/// let p = reynolds_propagate([0.05_f64, 0.2, 1e-6], [0.0; 3], None).unwrap();
/// assert_eq!(p.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`reynolds_u`].
///
/// # See also
///
/// - [`reynolds_u`]: one measured number for each input.
pub fn reynolds_propagate<T: Float>(
    x: [T; 3],
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = reynolds(x[0], x[1], x[2])?;
    let sd = std_dev;
    crate::uncertain_friction::reynolds(plain, x, sd, corr, true)
}

/// Gives the Darcy friction factor for measured inputs, with the standard deviation of each output.
///
/// Same as [`darcy_friction_factor`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. Near a place where the
/// formula changes, the result has the near_limit warning, or an output is unavailable when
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
/// use ricemath_fluid_network::{Measured, darcy::darcy_friction_factor_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let v = [1e5_f64, 1e-3];
/// let u = darcy_friction_factor_u(m(v[0]), m(v[1])).unwrap();
/// assert_eq!(u.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Use [`darcy_friction_factor_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`darcy_friction_factor`]: the plain call.
pub fn darcy_friction_factor_u<T: Float>(
    re: Measured<T>,
    rel_roughness: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [re.value, rel_roughness.value];
    let sd = [re.std_dev, rel_roughness.std_dev];
    let plain = darcy_friction_factor(x[0], x[1])?;
    let p = crate::uncertain_friction::friction(plain, x, sd, None, false, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the Darcy friction factor with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`darcy_friction_factor`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`darcy_friction_factor_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::darcy_friction_factor_propagate;
/// // Test numbers.
/// let p = darcy_friction_factor_propagate([1e5_f64, 1e-3], [0.0; 2], None).unwrap();
/// assert_eq!(p.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`darcy_friction_factor_u`].
///
/// # See also
///
/// - [`darcy_friction_factor_u`]: one measured number for each input.
pub fn darcy_friction_factor_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = darcy_friction_factor(x[0], x[1])?;
    let sd = std_dev;
    crate::uncertain_friction::friction(plain, x, sd, corr, false, true)
}

/// Gives the Colebrook-White factor and its slope for measured inputs, with the standard deviation of each output.
///
/// Same as [`colebrook_friction_factor`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. Near a place where the
/// formula changes, the result has the near_limit warning, or an output is unavailable when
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
/// use ricemath_fluid_network::{Measured, darcy::colebrook_friction_factor_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let v = [1e5_f64, 1e-3];
/// let [a, _] = colebrook_friction_factor_u(m(v[0]), m(v[1])).unwrap();
/// assert!(a.is_available());
/// ```
///
/// # How it fits
///
/// Use [`colebrook_friction_factor_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`colebrook_friction_factor`]: the plain call.
pub fn colebrook_friction_factor_u<T: Float>(
    re: Measured<T>,
    rel_roughness: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [re.value, rel_roughness.value];
    let sd = [re.std_dev, rel_roughness.std_dev];
    let plain = colebrook_friction_factor(x[0], x[1])?;
    Ok(pair_u(crate::uncertain_friction::colebrook(
        plain, x, sd, None, false,
    )?))
}

/// Gives the Colebrook-White factor and its slope with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`colebrook_friction_factor`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`colebrook_friction_factor_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::colebrook_friction_factor_propagate;
/// // Test numbers.
/// let [a, _] = colebrook_friction_factor_propagate([1e5_f64, 1e-3], [0.0; 2], None).unwrap();
/// assert_eq!(a.available().unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`colebrook_friction_factor_u`].
///
/// # See also
///
/// - [`colebrook_friction_factor_u`]: one measured number for each input.
pub fn colebrook_friction_factor_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<[Output<Propagated<T, 2>>; 2], UncertainError> {
    let plain = colebrook_friction_factor(x[0], x[1])?;
    let sd = std_dev;
    crate::uncertain_friction::colebrook(plain, x, sd, corr, true)
}

/// Gives the Churchill friction factor for measured inputs, with the standard deviation of each output.
///
/// Same as [`churchill_friction_factor`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. Near a place where the
/// formula changes, the result has the near_limit warning, or an output is unavailable when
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
/// use ricemath_fluid_network::{Measured, darcy::churchill_friction_factor_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let v = [1e5_f64, 1e-3];
/// let u = churchill_friction_factor_u(m(v[0]), m(v[1])).unwrap();
/// assert_eq!(u.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Use [`churchill_friction_factor_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`churchill_friction_factor`]: the plain call.
pub fn churchill_friction_factor_u<T: Float>(
    re: Measured<T>,
    rel_roughness: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [re.value, rel_roughness.value];
    let sd = [re.std_dev, rel_roughness.std_dev];
    let plain = churchill_friction_factor(x[0], x[1])?;
    let p = crate::uncertain_friction::explicit(plain, x, sd, None, false, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the Churchill friction factor with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`churchill_friction_factor`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`churchill_friction_factor_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::churchill_friction_factor_propagate;
/// // Test numbers.
/// let p = churchill_friction_factor_propagate([1e5_f64, 1e-3], [0.0; 2], None).unwrap();
/// assert_eq!(p.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`churchill_friction_factor_u`].
///
/// # See also
///
/// - [`churchill_friction_factor_u`]: one measured number for each input.
pub fn churchill_friction_factor_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = churchill_friction_factor(x[0], x[1])?;
    let sd = std_dev;
    crate::uncertain_friction::explicit(plain, x, sd, corr, false, true)
}

/// Gives the Haaland friction factor for measured inputs, with the standard deviation of each output.
///
/// Same as [`haaland_friction_factor`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. Near a place where the
/// formula changes, the result has the near_limit warning, or an output is unavailable when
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
/// use ricemath_fluid_network::{Measured, darcy::haaland_friction_factor_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let v = [1e5_f64, 1e-3];
/// let u = haaland_friction_factor_u(m(v[0]), m(v[1])).unwrap();
/// assert_eq!(u.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Use [`haaland_friction_factor_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`haaland_friction_factor`]: the plain call.
pub fn haaland_friction_factor_u<T: Float>(
    re: Measured<T>,
    rel_roughness: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [re.value, rel_roughness.value];
    let sd = [re.std_dev, rel_roughness.std_dev];
    let plain = haaland_friction_factor(x[0], x[1])?;
    let p = crate::uncertain_friction::explicit(plain, x, sd, None, true, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the Haaland friction factor with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`haaland_friction_factor`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`haaland_friction_factor_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::haaland_friction_factor_propagate;
/// // Test numbers.
/// let p = haaland_friction_factor_propagate([1e5_f64, 1e-3], [0.0; 2], None).unwrap();
/// assert_eq!(p.std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`haaland_friction_factor_u`].
///
/// # See also
///
/// - [`haaland_friction_factor_u`]: one measured number for each input.
pub fn haaland_friction_factor_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = haaland_friction_factor(x[0], x[1])?;
    let sd = std_dev;
    crate::uncertain_friction::explicit(plain, x, sd, corr, true, true)
}

/// Gives the Darcy-Weisbach loss and its slope for measured inputs, with the standard deviation of each output.
///
/// Same as [`darcy_weisbach_loss`], with one [`Measured`] for each input in the same order. The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. Near a place where the
/// formula changes, the result has the near_limit warning, or an output is unavailable when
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
/// use ricemath_fluid_network::{Measured, darcy::darcy_weisbach_loss_u};
/// let m = |v| Measured::new(v, 0.0).unwrap();
/// // Test numbers.
/// let v = [0.1_f64, 500.0, 0.3, 1e-4, 1e-6];
/// let [a, _] = darcy_weisbach_loss_u(m(v[0]), m(v[1]), m(v[2]), m(v[3]), m(v[4])).unwrap();
/// assert!(a.is_available());
/// ```
///
/// # How it fits
///
/// Use [`darcy_weisbach_loss_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`darcy_weisbach_loss`]: the plain call.
pub fn darcy_weisbach_loss_u<T: Float>(
    q: Measured<T>,
    length: Measured<T>,
    diameter: Measured<T>,
    roughness: Measured<T>,
    viscosity: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [
        q.value,
        length.value,
        diameter.value,
        roughness.value,
        viscosity.value,
    ];
    let sd = [
        q.std_dev,
        length.std_dev,
        diameter.std_dev,
        roughness.std_dev,
        viscosity.std_dev,
    ];
    let plain = darcy_weisbach_loss(x[0], x[1], x[2], x[3], x[4])?;
    Ok(pair_u(crate::uncertain_friction::loss(
        plain, x, sd, None, false, GRAVITY, false,
    )?))
}

/// Gives the Darcy-Weisbach loss and its slope with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`darcy_weisbach_loss`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`darcy_weisbach_loss_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::darcy::darcy_weisbach_loss_propagate;
/// // Test numbers.
/// let [a, _] = darcy_weisbach_loss_propagate([0.1_f64, 500.0, 0.3, 1e-4, 1e-6], [0.0; 5], None).unwrap();
/// assert_eq!(a.available().unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`darcy_weisbach_loss_u`].
///
/// # See also
///
/// - [`darcy_weisbach_loss_u`]: one measured number for each input.
pub fn darcy_weisbach_loss_propagate<T: Float>(
    x: [T; 5],
    std_dev: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
) -> Result<[Output<Propagated<T, 5>>; 2], UncertainError> {
    let plain = darcy_weisbach_loss(x[0], x[1], x[2], x[3], x[4])?;
    let sd = std_dev;
    crate::uncertain_friction::loss(plain, x, sd, corr, false, GRAVITY, true)
}

#[cfg(test)]
mod mutation_tests {
    #[test]
    fn laminar_friction_has_exact_negative_derivative() {
        // Given Re = 8, when evaluating laminar friction, then f = 8 and f' = -1.
        let (factor, slope) = super::friction(8.0_f64, 0.0);
        assert_eq!(factor.to_bits(), 8.0_f64.to_bits());
        assert_eq!(slope.to_bits(), (-1.0_f64).to_bits());
    }
}
