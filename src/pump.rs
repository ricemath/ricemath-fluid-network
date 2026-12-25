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

/// Checks the three points in signature order. The error name is always `points`.
fn check_points<T: Float>(points: [[T; 2]; 3]) -> Result<(), Error> {
    let [
        [flow_shut, head_shut],
        [flow_mid, head_mid],
        [flow_end, head_end],
    ] = points;
    for value in points.into_iter().flatten() {
        check_finite("points", value)?;
    }
    let ordered = flow_shut.abs().to_f64().to_bits() == 0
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

/// Builds a pump curve from one design point. Use it when you know only the flow and the head
/// at which the pump is meant to work.
///
/// The power-law curve `h = h0 - r q^2` through one design point.
///
/// # Usage
///
/// Use a single design point when three measured points are unavailable; otherwise use
/// [`pump_curve_three_points`]. Both inputs must be finite and positive: `flow` in
/// m^3/s, `head` in m. Convert flow units before fitting; zero flow is not a design point.
/// The shutoff head is `4/3` of the design head and the head is 0 at twice the design
/// flow: `[h0, r, c] = [4 head / 3, head / flow / flow / 3, 2]`. `flow` is in m^3/s and
/// `head` is in m.
///
/// # Errors
///
/// [`Error::InvalidInput`] `flow` or `head` when non-finite or nonpositive;
/// [`Error::NoValue`] when a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pump_curve_one_point;
/// // Test numbers: 1 m^3/s at 3 m. The three results are exact.
/// let [h0, r, c] = pump_curve_one_point(1.0_f64, 3.0).unwrap();
/// assert_eq!(
///     (h0.to_bits(), r.to_bits(), c.to_bits()),
///     (4.0_f64.to_bits(), 1.0_f64.to_bits(), 2.0_f64.to_bits())
/// );
/// ```
///
/// # How it fits
///
/// Give the result to [`pump_gain`]. If you have measured points, use
/// [`pump_curve_three_points`], which also fits the exponent.
///
/// # See also
///
/// [`pump_curve_three_points`]: fit three supplied points; [`pump_gain`]: evaluate the curve.
/// # References
/// - No outside source: the method is defined or derived in the method section.
/// - Method: docs/methods/pump.md#pump_curve_one_point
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

/// Builds a pump curve from three measured points. Use it when you have a no-flow point and two
/// more points from the data sheet of the pump.
///
/// The power-law curve `h = h0 - r q^c` through three points.
///
/// # Usage
///
/// Fit measured points including shutoff; use [`pump_curve_one_point`] for one point.
/// All values must be finite, with `0 < q1 < q2` and `h0 > h1 > h2 >= 0`.
/// Keep points in increasing flow order and supply head in m, not pressure units.
/// `points` is `[[0, h0], [q1, h1], [q2, h2]]` (flow in m^3/s, head in m). The exponent
/// uses `ln_1p` of the small ratios, so nearly equal flows keep their digits:
/// `c = ln_1p((h1 - h2) / (h0 - h1)) / ln_1p((q2 - q1) / q1)`,
/// `r = (h0 - h1) / q1^c`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `points` when a value is not finite, the first flow is not 0,
/// or either ordering `0 < q1 < q2` or `h0 > h1 > h2 >= 0` fails; [`Error::NoValue`] when `r` or `c` is
/// not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pump_curve_three_points;
/// // Test numbers: (0, 3), (1, 2), (2, 1). The ratios are equal, so c = 1 exactly.
/// let [h0, r, c] = pump_curve_three_points([[0.0_f64, 3.0], [1.0, 2.0], [2.0, 1.0]]).unwrap();
/// assert_eq!(
///     (h0.to_bits(), r.to_bits(), c.to_bits()),
///     (3.0_f64.to_bits(), 1.0_f64.to_bits(), 1.0_f64.to_bits())
/// );
/// ```
///
/// # How it fits
///
/// Give the result to [`pump_gain`]. When you know only the design point, use
/// [`pump_curve_one_point`].
///
/// # See also
///
/// [`pump_curve_one_point`]: fit one design point; [`pump_gain`]: evaluate the curve.
/// # References
/// - No outside source: the method is defined or derived in the method section.
/// - Method: docs/methods/pump.md#pump_curve_three_points
pub fn pump_curve_three_points<T: Float>(points: [[T; 2]; 3]) -> Result<[T; 3], Error> {
    check_points(points)?;
    let [[_, shutoff], [flow_mid, head_mid], [flow_end, head_end]] = points;
    let head_ratio = (head_mid - head_end) / (shutoff - head_mid);
    let flow_ratio = (flow_end - flow_mid) / flow_mid;
    let exponent = head_ratio.ln_1p() / flow_ratio.ln_1p();
    let coefficient = (shutoff - head_mid) / flow_mid.powf(exponent);
    values([shutoff, coefficient, exponent])
}

/// Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in
/// a network.
///
/// The head gain of a pump at a relative speed, and its derivative: `[h, dh/dq]`.
///
/// # Usage
///
/// Evaluate a fitted curve; use [`pump_curve_one_point`] or [`pump_curve_three_points`]
/// to obtain it. `curve = [h0, r, c]` is finite: head `h0 > 0` in m, `r >= 0`, `c > 0`;
/// `r` has units m/(m^3/s)^c. `speed > 0` is a finite ratio, not a speed in rpm.
/// Flow `q >= 0` is finite in m^3/s; reverse flow is unsupported.
/// The affinity laws give `h(q, s) = s^2 h(q / s, 1)` in m and a nonpositive slope.
/// At zero flow, an exponent below 1 gives a non-finite slope.
///
/// # Errors
///
/// [`Error::InvalidInput`] `curve` when any entry is non-finite, `h0 <= 0`, `r < 0`,
/// or `c <= 0`; `speed` when non-finite or nonpositive; `q` when non-finite or negative;
/// [`Error::NoValue`] when a result is not finite (the slope at `q = 0` when `c < 1`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pump_gain;
/// // Test numbers: h = 4 - q^2 at speed 1 and q = 0. The head is the shutoff head.
/// let [h, g] = pump_gain([4.0_f64, 1.0, 2.0], 1.0, 0.0).unwrap();
/// assert_eq!(h.to_bits(), 4.0_f64.to_bits());
/// assert_eq!(g.abs().to_bits(), 0);
/// ```
///
/// # How it fits
///
/// Build the `curve` with [`pump_curve_one_point`] or [`pump_curve_three_points`] first.
/// Method: the [affinity laws](https://en.wikipedia.org/wiki/Affinity_laws).
///
/// # See also
///
/// [`pump_curve_one_point`]: build a quadratic; [`pump_curve_three_points`]: fit an exponent.
/// # References
/// - No outside source: the method is defined or derived in the method section.
/// - Method: docs/methods/pump.md#pump_gain
/// - Gap: textbook formula; no source was read.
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

/// Gives the flow of a pump at a head that you ask for. It is the reverse of
/// [`pump_gain`].
///
/// The flow at a requested pump head gain and its derivative: `[q, dq/dh]`.
///
/// # Usage
///
/// Invert the power-law curve `[h0, r, c]` at a relative speed. The curve entries
/// must be finite with `h0 > 0`, `r > 0`, and `c > 0`; speed must be finite and
/// positive and head must be finite and nonnegative. The returned flow is in m^3/s.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`curve`, `speed`, or
/// `head`). [`Error::NoValue`] is returned at or above shutoff, or when a result is
/// not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pump::pump_flow_at_head;
/// let [q, dq_dh] = pump_flow_at_head([4.0_f64, 1.0, 2.0], 1.0, 3.0).unwrap();
/// assert!((q - 1.0).abs() < 1e-14);
/// assert!((dq_dh + 0.5).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Build the curve with [`pump_curve_one_point`] or [`pump_curve_three_points`] first.
/// [`pump_gain`] gives the head at a flow. Method: the [Affinity
/// laws](https://en.wikipedia.org/wiki/Affinity_laws).
///
/// # See also
///
/// [`pump_gain`]: evaluate the head gain and its flow derivative.
/// # References
/// - No outside source: the method is defined or derived in the method section.
/// - Method: docs/methods/pump.md#pump_flow_at_head
pub fn pump_flow_at_head<T: Float>(curve: [T; 3], speed: T, head: T) -> Result<[T; 2], Error> {
    let [shutoff, coefficient, exponent] = curve;
    check_positive("curve", shutoff)?;
    check_positive("curve", coefficient)?;
    check_positive("curve", exponent)?;
    check_positive("speed", speed)?;
    check_non_negative("head", head)?;
    let s2 = speed * speed;
    let u = speed.powf(T::TWO - exponent);
    let d = s2 * shutoff - head;
    if d <= T::ZERO {
        return Err(Error::NoValue {
            reason: "head is at or above pump shutoff",
        });
    }
    let q = (d / (coefficient * u)).powf(T::ONE / exponent);
    let slope = -(q / (exponent * d));
    values([q, slope])
}

mod uncertain_u;
pub use self::uncertain_u::*;
