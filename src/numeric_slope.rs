//! Slopes by central differences, for the forms with uncertainty.
//!
//! First-order independent errors: `s^2 = sum (df/dx_i s_i)^2`. Accept a slope only
//! when left, right and two step widths agree. Corners and infinite slopes fail.

use num_core::measured::{Unavailable, UncertainError, Warning, WarningKind};
use crate::float::Float;

/// Largest relative step, based on the value or its standard deviation.
const STEP: f64 = 1e-3;
/// Number of step widths, each a quarter of its predecessor.
const TRIES: usize = 8;
const NO_SLOPE: UncertainError = UncertainError::Unavailable(Unavailable {
    reason: "no single finite slope at this input",
});

fn noise(h: f64, values: [f64; 3]) -> f64 {
    let largest = values.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
    256.0 * f64::EPSILON * largest / h
}

fn both_sides(g: &impl Fn(f64) -> Option<f64>, x: f64, f0: f64, h: f64) -> Option<f64> {
    let (right1, left1) = (g(x + h)?, g(x - h)?);
    let (right2, left2) = (g(x + 0.5 * h)?, g(x - 0.5 * h)?);
    let right = (4.0 * right2 - 3.0 * f0 - right1) / h;
    let left = (3.0 * f0 - 4.0 * left2 + left1) / h;
    let wide = (right1 - left1) / (2.0 * h);
    let narrow = (right2 - left2) / h;
    let slope = (4.0 * narrow - wide) / 3.0;
    let bend = (right1 - 2.0 * f0 + left1).abs() / h;
    let limit = 1e-4 * (right.abs() + left.abs()) + 1e-3 * bend + noise(h, [f0, right1, left1]);
    let agree = (right - left).abs() <= limit && (slope - narrow).abs() <= limit;
    (agree && slope.is_finite()).then_some(slope)
}

fn one_side(g: &impl Fn(f64) -> Option<f64>, x: f64, f0: f64, h: f64, side: f64) -> Option<f64> {
    let (a, b, c) = (g(x + side * h)?, g(x + side * 0.5 * h)?, g(x + side * 0.25 * h)?);
    let wide = (4.0 * b - 3.0 * f0 - a) / h;
    let narrow = (4.0 * c - 3.0 * f0 - b) / (0.5 * h);
    let slope = side * (4.0 * narrow - wide) / 3.0;
    let limit = 1e-3 * narrow.abs() + noise(h, [f0, a, b]);
    ((wide - narrow).abs() <= limit && slope.is_finite()).then_some(slope)
}

fn slope(g: &impl Fn(f64) -> Option<f64>, x: f64, u: f64) -> Option<f64> {
    let f0 = g(x)?;
    let first = STEP * x.abs().max(u);
    let steps = || core::iter::successors(Some(first), |h| Some(0.25 * h)).take(TRIES);
    if let Some(s) = steps().find_map(|h| both_sides(g, x, f0, h)) { return Some(s); }
    let last = steps().last()?;
    match (g(x - last), g(x + last)) {
        (None, Some(_)) => steps().find_map(|h| one_side(g, x, f0, h, 1.0)),
        (Some(_), None) => steps().find_map(|h| one_side(g, x, f0, h, -1.0)),
        _ => None,
    }
}

fn with_input<const N: usize>(x: &[f64; N], i: usize, v: f64) -> [f64; N] {
    let mut y = *x;
    if let Some(c) = y.get_mut(i) { *c = v; }
    y
}

/// Standard deviations of independent inputs. Exact inputs are not varied.
///
/// # Errors
/// A result has no single finite slope for an uncertain input.
pub(crate) fn std_devs<const N: usize, const M: usize>(
    f: impl Fn(&[f64; N]) -> Option<[f64; M]>,
    names: &[&static
