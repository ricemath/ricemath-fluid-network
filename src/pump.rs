//! Pump head curves: the curve `h = h0 - r q^c` from one design point or from three points,
//! and the head gain of a pump at a relative speed (the affinity laws) with its derivative.
//!
//! Status: planned. Row `PUMP-CURVES` writes this module and its test file `tests/pump.rs`,
//! and sets `status: implemented` in `spec/pump.yaml`. Nothing else is in this file yet.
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
