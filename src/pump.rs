//! Pump head curves: the curve `h = h0 - r q^c` from one design point or from three points,
//! and the head gain of a pump at a relative speed (the affinity laws) with its derivative.
//!
//! Status: implemented. Row `PUMP-CURVES` wrote this module, its test file `tests/pump.rs`
//! and `status: implemented` in `spec/pump.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes). A curve is `[h0, r, c]`: the shutoff head
//! `h0` (m), the coefficient `r` and the exponent `c` of `h = h0 - r q^c` (q in m^3/s,
//! `q >= 0`: the pump does not run backwards in release 0.1).
//!
//! ```text
//! pub fn pump_curve_one_point<T: Float>(flow: T, head: T) -> Result<[T; 3], Error>
//! pub fn pump_curve_three_points<T: Float>(points: [[T; 2]; 3]) -> Result<[T; 3], Error>
//! pub fn pump_gain<T: Float>(curve: [T; 3], speed: T, q: T) -> Result<[T; 2], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/pump.yaml` | `pump_curve_one_point`, `pump_curve_three_points`, `pump_gain` | `values.tsv pump_curve_one_point`, `pump_curve_three_points`, `pump_gain` |
//!
//! Input rules (checked first, in this order). `pump_curve_one_point`: `flow`, `head` finite
//! and greater than 0. `pump_curve_three_points`: `points = [[0, h0], [q1, h1], [q2, h2]]`
//! (flow, head), all finite, the first flow exactly 0, `0 < q1 < q2`, `h0 > h1 > h2 >= 0`,
//! else `InvalidInput` `points`. `pump_gain`: `curve` finite with `h0 > 0`, `r >= 0`,
//! `c > 0` (`curve`); `speed` finite and greater than 0; `q` finite and not less than 0. A
//! result that is not finite (for example the slope at `q = 0` when `c < 1`, or `r` of a
//! steep three-point curve): `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `pump_curve_one_point`,
//! `pump_curve_three_points`, `pump_gain`; the plain `ln(q2 / q1)` fails a fixture row):
//!
//! ```text
//! one point (the quadratic through (0, 4/3 head), (flow, head), (2 flow, 0)):
//!   [4 * head / 3, head / flow / flow / 3, 2]
//! three points: c = ln_1p((h1 - h2) / (h0 - h1)) / ln_1p((q2 - q1) / q1);
//!   [h0, (h0 - h1) / powf(q1, c), c]
//! gain at speed s (h(q, s) = s^2 h(q / s, 1)): s2 = s * s; u = powf(s, 2 - c);
//!   t = powf(q, c - 1); h = s2 * h0 - r * u * (t * q); g = -(c * r * u * t)
//! ```
//!
//! The result of `pump_gain` is `[h, dh/dq]` (a head gain; the slope is not more than 0).

use crate::error::{Error, check_finite, check_non_negative, check_positive, invalid, values};
use crate::float::Float;

/// True for +0 and -0. Both are the shutoff flow of a three-point curve.
fn is_zero<T: Float>(v: T) -> bool {
    v.abs().to_f64().to_bits() == 0
}

/// Checks the three points in signature order. The error name is always `points`.
fn check_points<T: Float>(points: [[T; 2]; 3]) -> Result<(), Error> {
    let [
        [flow_shut, head_shut],
        [flow_mid, head_mid],
        [flow_end, head_end],
    ] = points;
    check_finite("points", flow_shut)?;
    check_finite("points", head_shut)?;
    check_finite("points", flow_mid)?;
    check_finite("points", head_mid)?;
    check_finite("points", flow_end)?;
    check_finite("points", head_end)?;
    let ordered = is_zero(flow_shut)
        && flow_mid > T::ZERO
        && flow_mid < flow_end
        && head_shut > head_mid
        && head_mid > head_end
        && head_end >= T::ZERO;
    if ordered {
        Ok(())
    } else {
        Err(invalid(
            "points",
            "must be (0, h0), (q1, h1), (q2, h2) with 0 < q1 < q2 and h0 > h1 > h2 >= 0",
        ))
    }
}

/// The power-law curve `h = h0 - r q^2` through one design point.
///
/// The shutoff head is `4/3` of the design head and the head is 0 at twice the design
/// flow: `[h0, r, c] = [4 head / 3, head / flow / flow / 3, 2]`. `flow` is in m^3/s and
/// `head` is in m.
///
/// # Errors
///
/// [`Error::InvalidInput`] `flow` or `head` when it is not finite and greater than 0;
/// [`Error::NoValue`] when a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pump::pump_curve_one_point;
/// // Test numbers: 1 m^3/s at 3 m. The three results are exact.
/// let [h0, r, c] = pump_curve_one_point(1.0_f64, 3.0).unwrap();
/// assert_eq!(
///     (h0.to_bits(), r.to_bits(), c.to_bits()),
///     (4.0_f64.to_bits(), 1.0_f64.to_bits(), 2.0_f64.to_bits())
/// );
/// ```
pub fn pump_curve_one_point<T: Float>(flow: T, head: T) -> Result<[T; 3], Error> {
    check_positive("flow", flow)?;
    check_positive("head", head)?;
    let three = T::from_f64(3.0);
    values([
        T::from_f64(4.0) * head / three,
        head / flow / flow / three,
        T::TWO,
    ])
}

/// The power-law curve `h = h0 - r q^c` through three points.
///
/// `points` is `[[0, h0], [q1, h1], [q2, h2]]` (flow in m^3/s, head in m). The exponent
/// uses `ln_1p` of the small ratios, so nearly equal flows keep their digits:
/// `c = ln_1p((h1 - h2) / (h0 - h1)) / ln_1p((q2 - q1) / q1)`,
/// `r = (h0 - h1) / q1^c`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `points` when a value is not finite, the first flow is not 0,
/// or not `0 < q1 < q2` and `h0 > h1 > h2 >= 0`; [`Error::NoValue`] when `r` or `c` is
/// not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pump::pump_curve_three_points;
/// // Test numbers: (0, 3), (1, 2), (2, 1). The ratios are equal, so c = 1 exactly.
/// let [h0, r, c] = pump_curve_three_points([[0.0_f64, 3.0], [1.0, 2.0], [2.0, 1.0]]).unwrap();
/// assert_eq!(
///     (h0.to_bits(), r.to_bits(), c.to_bits()),
///     (3.0_f64.to_bits(), 1.0_f64.to_bits(), 1.0_f64.to_bits())
/// );
/// ```
pub fn pump_curve_three_points<T: Float>(points: [[T; 2]; 3]) -> Result<[T; 3], Error> {
    check_points(points)?;
    let [[_, shutoff], [flow_mid, head_mid], [flow_end, head_end]] = points;
    let head_ratio = (head_mid - head_end) / (shutoff - head_mid);
    let flow_ratio = (flow_end - flow_mid) / flow_mid;
    let exponent = head_ratio.ln_1p() / flow_ratio.ln_1p();
    let coefficient = (shutoff - head_mid) / flow_mid.powf(exponent);
    values([shutoff, coefficient, exponent])
}

/// The head gain of a pump at a relative speed, and its derivative: `[h, dh/dq]`.
///
/// Affinity laws: `h(q, s) = s^2 h(q / s, 1)` with `h(q, 1) = h0 - r q^c`. In the order
/// the fixture rows were measured: `s2 = s * s`, `u = s^(2 - c)`, `t = q^(c - 1)`,
/// `h = s2 * h0 - r * u * (t * q)`, `dh/dq = -(c * r * u * t)`. The slope is not more
/// than 0. `q` is in m^3/s and `h` is in m.
///
/// # Errors
///
/// [`Error::InvalidInput`] `curve` when `h0` is not finite and greater than 0, `r` is not
/// finite and not less than 0, or `c` is not finite and greater than 0; `speed` when it
/// is not finite and greater than 0; `q` when it is not finite and not less than 0;
/// [`Error::NoValue`] when a result is not finite (the slope at `q = 0` when `c < 1`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pump::pump_gain;
/// // Test numbers: h = 4 - q^2 at speed 1 and q = 0. The head is the shutoff head.
/// let [h, g] = pump_gain([4.0_f64, 1.0, 2.0], 1.0, 0.0).unwrap();
/// assert_eq!(h.to_bits(), 4.0_f64.to_bits());
/// assert_eq!(g.abs().to_bits(), 0);
/// ```
pub fn pump_gain<T: Float>(curve: [T; 3], speed: T, q: T) -> Result<[T; 2], Error> {
    let [shutoff, coefficient, exponent] = curve;
    check_positive("curve", shutoff)?;
    check_non_negative("curve", coefficient)?;
    check_positive("curve", exponent)?;
    check_positive("speed", speed)?;
    check_non_negative("q", q)?;
    let s2 = speed * speed;
    let u = speed.powf(T::TWO - exponent);
    let t = q.powf(exponent - T::ONE);
    let head = s2 * shutoff - coefficient * u * (t * q);
    let slope = -(exponent * coefficient * u * t);
    values([head, slope])
}
