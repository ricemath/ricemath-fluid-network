//! The `_u` and `_propagate` forms of the functions of this module (re-exported by the module).

use super::{Float, pump_curve_one_point, pump_flow_at_head, pump_gain};

use crate::uncertain::{Measured, Output, Propagated, Uncertain, UncertainError, Warning};
use crate::uncertain::{at, combine, corr_f64, mul, pair, pair_u, put, specs};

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
/// # References
/// - Same method as `pump_curve_one_point`.
pub fn pump_curve_one_point_u<T: Float>(
    flow: Measured<T>,
    head: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 3], UncertainError> {
    let [a, b, c] = core(
        [flow.value(), head.value()],
        [flow.std_dev(), head.std_dev()],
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
/// # References
/// - Same method as `pump_curve_one_point`.
pub fn pump_curve_one_point_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<[Output<Propagated<T, 2>>; 3], UncertainError> {
    core(x, std_dev, corr, true)
}

const GAIN_NAMES: [&str; 5] = ["h0", "r", "c", "speed", "q"];
const INVERSE_NAMES: [&str; 5] = ["h0", "r", "c", "speed", "head"];

fn gain_core<T: Float>(
    x: [T; 5],
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    full: bool,
) -> Result<[Output<Propagated<T, 5>>; 2], UncertainError> {
    let [h0, r, c, speed, q] = x;
    let [ph, pg] = pump_gain([h0, r, c], speed, q)?;
    let s = specs(GAIN_NAMES, &x, &sd, [0.0; 5])?;
    let m = corr_f64(corr)?;
    let (a, b, e, v, f) = (
        at(&s, 0).x,
        at(&s, 1).x,
        at(&s, 2).x,
        at(&s, 3).x,
        at(&s, 4).x,
    );
    let u = <f64 as Float>::powf(v, 2.0 - e);
    let qe = <f64 as Float>::powf(f, e);
    let qe1 = <f64 as Float>::powf(f, e - 1.0);
    let ratio = <f64 as Float>::ln(f) - <f64 as Float>::ln(v);
    let gh = [
        v * v,
        -mul(u, qe),
        -mul(mul(b, u), mul(qe, ratio)),
        2.0 * v * a - mul(mul(b * (2.0 - e), <f64 as Float>::powf(v, 1.0 - e)), qe),
        -mul(mul(b * e, u), qe1),
    ];
    let gg = [
        0.0,
        -mul(e * u, qe1),
        -mul(mul(b, u), mul(qe1, 1.0 + e * ratio)),
        -mul(
            mul(b * e * (2.0 - e), <f64 as Float>::powf(v, 1.0 - e)),
            qe1,
        ),
        -mul(
            mul(e * (e - 1.0), mul(b, u)),
            <f64 as Float>::powf(f, e - 2.0),
        ),
    ];
    let o = |plain: T, g: [f64; 5]| combine(plain, &s, &m, &[g], 0.0, "q", full);
    pair(o(ph, gh), o(pg, gg))
}

/// Gives the pump head gain and its slope for measured inputs, with the standard deviation of
/// each output.
///
/// Same as [`pump_gain`], with one [`Measured`] for each curve entry, the speed and the flow.
/// The values have the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. A flow near 0 gives the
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
/// use ricemath_fluid_network::{Measured, pump::pump_gain_u};
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// // Test numbers.
/// let [h, _] = pump_gain_u([m(4.0_f64), m(1.0), m(2.0)], m(1.0), m(1.0)).unwrap();
/// assert!(h.available().unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Use [`pump_gain_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`pump_gain`]: the plain call.
/// # References
/// - Same method as `pump_gain`.
pub fn pump_gain_u<T: Float>(
    curve: [Measured<T>; 3],
    speed: Measured<T>,
    q: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let [a, b, c] = curve;
    let ms = [a, b, c, speed, q];
    let x = ms.map(|m| m.value());
    let sd = ms.map(|m| m.std_dev());
    Ok(pair_u(gain_core(x, sd, None, false)?))
}

/// Gives the pump head gain and its slope with the full gradient and a correlation matrix.
///
/// The arrays are in the order `[h0, r, c, speed, q]`.
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`pump_gain_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pump::pump_gain_propagate;
/// // Test numbers.
/// let x = [4.0_f64, 1.0, 2.0, 1.0, 1.0];
/// let [h, _] = pump_gain_propagate(x, [0.0, 0.0, 0.0, 0.0, 0.1], None).unwrap();
/// assert!(h.available().unwrap().gradient[4] < 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`pump_gain_u`].
///
/// # See also
///
/// - [`pump_gain_u`]: the uncertain call.
/// # References
/// - Same method as `pump_gain`.
pub fn pump_gain_propagate<T: Float>(
    x: [T; 5],
    std_dev: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
) -> Result<[Output<Propagated<T, 5>>; 2], UncertainError> {
    gain_core(x, std_dev, corr, true)
}

fn inverse_core<T: Float>(
    x: [T; 5],
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    full: bool,
) -> Result<[Output<Propagated<T, 5>>; 2], UncertainError> {
    let [h0, r, c, speed, head] = x;
    let [pq, pg] = pump_flow_at_head([h0, r, c], speed, head)?;
    let s = specs(INVERSE_NAMES, &x, &sd, [0.0; 5])?;
    let m = corr_f64(corr)?;
    let (a, b, e, v) = (at(&s, 0).x, at(&s, 1).x, at(&s, 2).x, at(&s, 3).x);
    let (q, g) = (pq.to_f64(), pg.to_f64());
    let d = v * v * a - at(&s, 4).x;
    let dd = [v * v, 0.0, 0.0, 2.0 * v * a, -1.0];
    let ln_ratio = <f64 as Float>::ln(v) - <f64 as Float>::ln(q);
    let mut gq = [0.0; 5];
    let mut gs = [0.0; 5];
    for (i, di) in dd.iter().enumerate() {
        let dq = q * di / (e * d);
        let extra = match i {
            1 => -q / (e * b),
            2 => q * ln_ratio / e,
            3 => -q * (2.0 - e) / (e * v),
            _ => 0.0,
        };
        let dq = dq + extra;
        let dlnc = if i == 2 { 1.0 / e } else { 0.0 };
        put(&mut gq, i, dq);
        put(&mut gs, i, g * (dq / q - dlnc - di / d));
    }
    // The distance to the shutoff, with its standard deviation.
    let sd_d = <f64 as Float>::sqrt(crate::uncertain::variance(&dd, &s, &m));
    let near = sd_d > 0.0 && d <= 2.0 * sd_d;
    let o = |plain: T, gr: [f64; 5]| {
        let mut out = combine(plain, &s, &m, &[gr], 0.0, "head", full);
        if let Output::Available(p) = &mut out {
            if near && p.warning.is_none() {
                p.warning = Some(Warning::NearLimit { input: "head" });
            }
        }
        out
    };
    pair(o(pq, gq), o(pg, gs))
}

/// Gives the pump flow at a head and its slope for measured inputs, with the standard
/// deviation of each output.
///
/// Same as [`pump_flow_at_head`], with one [`Measured`] for each curve entry, the speed and the
/// head. The values have the bits of the plain result.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty. A head within 2 standard
/// deviations of the shutoff gives the warning `near_limit`.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses (also a head at or above
/// the shutoff), [`UncertainError::InvalidStdDev`] for a bad `std_dev`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, pump::pump_flow_at_head_u};
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// // Test numbers.
/// let [q, _] = pump_flow_at_head_u([m(4.0_f64), m(1.0), m(2.0)], m(1.0), m(3.0)).unwrap();
/// assert!(q.available().unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Use [`pump_flow_at_head_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`pump_flow_at_head`]: the plain call.
/// # References
/// - Same method as `pump_flow_at_head`.
pub fn pump_flow_at_head_u<T: Float>(
    curve: [Measured<T>; 3],
    speed: Measured<T>,
    head: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let [a, b, c] = curve;
    let ms = [a, b, c, speed, head];
    let x = ms.map(|m| m.value());
    let sd = ms.map(|m| m.std_dev());
    Ok(pair_u(inverse_core(x, sd, None, false)?))
}

/// Gives the pump flow at a head and its slope with the full gradient and a correlation matrix.
///
/// The arrays are in the order `[h0, r, c, speed, head]`.
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`pump_flow_at_head_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pump::pump_flow_at_head_propagate;
/// // Test numbers.
/// let x = [4.0_f64, 1.0, 2.0, 1.0, 3.0];
/// let [q, _] = pump_flow_at_head_propagate(x, [0.0, 0.0, 0.0, 0.0, 0.1], None).unwrap();
/// assert!(q.available().unwrap().gradient[4] < 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`pump_flow_at_head_u`].
///
/// # See also
///
/// - [`pump_flow_at_head_u`]: the uncertain call.
/// # References
/// - Same method as `pump_flow_at_head`.
pub fn pump_flow_at_head_propagate<T: Float>(
    x: [T; 5],
    std_dev: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
) -> Result<[Output<Propagated<T, 5>>; 2], UncertainError> {
    inverse_core(x, std_dev, corr, true)
}

/// Three-point pump curve with independent uncertainty of its measured coordinates.
///
/// # Usage
/// Supply one measured value per coordinate; the shutoff flow must be exactly zero,
/// including its standard deviation. The result contains shutoff head, coefficient and exponent.
/// Precision: central differences in f64 require agreement of two sides and two widths;
/// standard deviations are rounded once. Nominal values retain the native plain bits.
///
/// # Errors
/// The nominal error, or no output when an uncertain coordinate has no finite slope.
/// A warning marks a nominal input within two standard deviations of the domain boundary.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{Measured, pump::pump_curve_three_points_u};
/// let p = [[0.0_f64, 60.0], [1.0, 50.0], [2.0, 20.0]]
///     .map(|row| row.map(Measured::exact));
/// let out = pump_curve_three_points_u(p).unwrap();
/// assert_eq!(out[0].value, 60.0);
/// ```
///
/// # See also
/// [`super::pump_curve_three_points`]: the plain curve fit.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/pump.md#pump_curve_three_points_u`
pub fn pump_curve_three_points_u<T: Float>(
    points: [[Measured<T>; 2]; 3],
) -> Result<[num_core::measured::Uncertain<T>; 3], UncertainError> {
    let nominal = super::pump_curve_three_points(points.map(|row| row.map(|m| m.value())))?;
    let [[q0, h0], [q1, h1], [q2, h2]] = points;
    crate::numeric_slope::evaluate(
        nominal,
        [q0, h0, q1, h1, q2, h2],
        ["q0", "h0", "q1", "h1", "q2", "h2"],
        |&[q0, h0, q1, h1, q2, h2]: &[f64; 6]| {
            super::pump_curve_three_points([[q0, h0], [q1, h1], [q2, h2]]).ok()
        },
    )
}
