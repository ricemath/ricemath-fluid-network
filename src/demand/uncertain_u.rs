//! The `_u` and `_propagate` forms of the functions of this module (re-exported by the module).

use super::{Float, emitter_flow, pressure_demand};

use crate::uncertain::{Measured, NO_LIMIT, Output, Propagated, Uncertain, UncertainError};
use crate::uncertain::{at, at2, combine, corr_f64, mul, pair, pair_u, put, specs};

const EMITTER_NAMES: [&str; 3] = ["coefficient", "exponent", "pressure"];
const DEMAND_NAMES: [&str; 5] = ["required", "p_min", "p_required", "pressure", "exponent"];

/// Values and gradients of the emitter above the seam (pressure >= 0), in `f64`.
fn emitter_right(c: f64, g: f64, p: f64) -> ([f64; 2], [[f64; 3]; 2]) {
    let t = <f64 as Float>::powf(p, g - 1.0);
    let s = mul(mul(g, c), t);
    let q = if p == 0.0 { 0.0 } else { c * (t * p) };
    let dq = [
        if p == 0.0 {
            0.0
        } else {
            <f64 as Float>::powf(p, g)
        },
        mul(q, <f64 as Float>::ln(p)),
        s,
    ];
    let ds = [
        mul(g, t),
        mul(mul(c, t), 1.0 + g * <f64 as Float>::ln(p)),
        mul(mul(g * (g - 1.0), c), <f64 as Float>::powf(p, g - 2.0)),
    ];
    ([q, s], [dq, ds])
}

fn emitter_core<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<[Output<Propagated<T, 3>>; 2], UncertainError> {
    let [xc, xe, xp] = x;
    let [pa, pb] = emitter_flow(xc, xe, xp)?;
    let s = specs(EMITTER_NAMES, &x, &sd, [0.0, 0.0, NO_LIMIT])?;
    let r = corr_f64(corr)?;
    let (c, e, p, up) = (at(&s, 0).x, at(&s, 1).x, at(&s, 2).x, at(&s, 2).u);
    let near = up > 0.0 && p.abs() <= 2.0 * up;
    let right_grads = if p > 0.0 {
        emitter_right(c, e, p).1
    } else {
        [[0.0; 3]; 2]
    };
    let (seam_vals, seam_grads) = emitter_right(c, e, 0.0);
    let one = |k: usize, plain: T| {
        let nominal_grad = right_grads.get(k).copied().unwrap_or([0.0; 3]);
        if near {
            let other = if p > 0.0 {
                [0.0; 3]
            } else {
                seam_grads.get(k).copied().unwrap_or([0.0; 3])
            };
            let step = at(&seam_vals, k).abs();
            let sides = [nominal_grad, other];
            combine(plain, &s, &r, &sides, step, "pressure", full)
        } else {
            combine(plain, &s, &r, &[nominal_grad], 0.0, "pressure", full)
        }
    };
    pair(one(0, pa), one(1, pb))
}

/// Gives the flow of an emitter and its slope for measured inputs, with the standard deviation
/// of each.
///
/// Same as [`emitter_flow`], with one [`Measured`] for each input in the same order. The value
/// has the bits of the plain result. At a pressure of 0 the flow has a corner (warning
/// `near_limit` on `pressure`); the slope output is unavailable when it jumps there.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty.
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
/// use ricemath_fluid_network::{Measured, emitter_flow_u};
/// // Test numbers: a pressure of 25 m with a standard deviation of 1 m.
/// let [q, _] = emitter_flow_u(
///     Measured::exact(0.001_f64),
///     Measured::exact(0.5),
///     Measured::new(25.0, 1.0).unwrap(),
/// )
/// .unwrap();
/// assert!(q.available().unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Use [`emitter_flow_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`emitter_flow`]: the plain call.
/// # References
/// - Same method as `emitter_flow`.
pub fn emitter_flow_u<T: Float>(
    coefficient: Measured<T>,
    exponent: Measured<T>,
    pressure: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [coefficient.value(), exponent.value(), pressure.value()];
    let sd = [
        coefficient.std_dev(),
        exponent.std_dev(),
        pressure.std_dev(),
    ];
    Ok(pair_u(emitter_core(x, sd, None, false)?))
}

/// Gives the flow of an emitter and its slope with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`emitter_flow`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`emitter_flow_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::emitter_flow_propagate;
/// // Test numbers.
/// let [q, _] = emitter_flow_propagate([0.001_f64, 0.5, 25.0], [0.0, 0.0, 1.0], None).unwrap();
/// assert!(q.available().unwrap().gradient[2] > 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`emitter_flow_u`].
///
/// # See also
///
/// - [`emitter_flow_u`]: one measured number for each input.
/// # References
/// - Same method as `emitter_flow`.
pub fn emitter_flow_propagate<T: Float>(
    x: [T; 3],
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<[Output<Propagated<T, 3>>; 2], UncertainError> {
    emitter_core(x, std_dev, corr, true)
}

/// Values and gradients of the middle region of `pressure_demand` at the pressure `p`.
fn demand_mid(r: f64, g: f64, pmin: f64, pre: f64, p: f64) -> ([f64; 2], [[f64; 5]; 2]) {
    let w = pre - pmin;
    let x = (p - pmin) / w;
    let t = <f64 as Float>::powf(x, g - 1.0);
    let q = mul(r, mul(t, x));
    let s = mul(mul(g, r), t) / w;
    let dx = [0.0, (x - 1.0) / w, -x / w, 1.0 / w, 0.0];
    let dw = [0.0, 1.0 / (w * w), -1.0 / (w * w), 0.0, 0.0];
    let lx = <f64 as Float>::ln(x);
    let t2 = <f64 as Float>::powf(x, g - 2.0);
    let mut gq = [0.0; 5];
    let mut gs = [0.0; 5];
    let cols = gq
        .iter_mut()
        .zip(gs.iter_mut())
        .zip(dx.iter().zip(dw.iter()));
    for ((a, b), (dxz, dwz)) in cols {
        *a = mul(mul(g, r), mul(t, *dxz));
        *b = mul(mul(g * (g - 1.0), r), mul(t2, *dxz)) / w + mul(mul(g, r), mul(t, *dwz));
    }
    let bumps = [
        (0, <f64 as Float>::powf(x, g), mul(g, t) / w),
        (4, mul(q, lx), mul(mul(r, t) / w, 1.0 + g * lx)),
    ];
    for (z, bq, bs) in bumps {
        if let (Some(a), Some(b)) = (gq.get_mut(z), gs.get_mut(z)) {
            *a += bq;
            *b += bs;
        }
    }
    ([q, s], [gq, gs])
}

fn demand_core<T: Float>(
    x: [T; 5],
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    full: bool,
) -> Result<[Output<Propagated<T, 5>>; 2], UncertainError> {
    let [x0, x1, x2, x3, x4] = x;
    let [pa, pb] = pressure_demand(x0, x1, x2, x3, x4)?;
    let lo = [0.0, NO_LIMIT, NO_LIMIT, NO_LIMIT, 0.0];
    let s = specs(DEMAND_NAMES, &x, &sd, lo)?;
    let r = corr_f64(corr)?;
    let v = |i: usize| at(&s, i).x;
    let (req, pmin, pre, p, g) = (v(0), v(1), v(2), v(3), v(4));
    let diff_sd = |a: usize, b: usize| {
        let (ua, ub) = (at(&s, a).u, at(&s, b).u);
        let var = ua * ua + ub * ub - 2.0 * at2(&r, a, b) * ua * ub;
        if var > 0.0 {
            <f64 as Float>::sqrt(var)
        } else {
            0.0
        }
    };
    let sdm = diff_sd(3, 1);
    let near_min = sdm > 0.0 && (p - pmin).abs() <= 2.0 * sdm;
    let sdx = diff_sd(3, 2);
    let near_max = sdx > 0.0 && (p - pre).abs() <= 2.0 * sdx;
    let low = ([0.0; 2], [[0.0; 5]; 2]);
    let mut high_g = [[0.0; 5]; 2];
    if let Some(row) = high_g.first_mut() {
        put(row, 0, 1.0);
    }
    let high = ([req, 0.0], high_g);
    let mid = demand_mid(req, g, pmin, pre, p.max(pmin).min(pre));
    // region order: nominal first, then the others that a seam brings near
    let nominal = if p <= pmin {
        0
    } else if p >= pre {
        2
    } else {
        1
    };
    let mut regions = [nominal; 3];
    let mut count = 1;
    for (k, want) in [(0, near_min), (1, near_min || near_max), (2, near_max)] {
        if want && k != nominal {
            put(&mut regions, count, k);
            count += 1;
        }
    }
    let pick = |k: usize| match k {
        0 => low,
        1 => mid,
        _ => high,
    };
    // the step of each output across the seams that are near
    let mut step = [0.0_f64; 2];
    if near_min {
        let m = demand_mid(req, g, pmin, pre, pmin).0;
        for (st, mk) in step.iter_mut().zip(m) {
            *st = st.max(mk.abs());
        }
    }
    if near_max {
        let m = demand_mid(req, g, pmin, pre, pre).0;
        for (st, (hk, mk)) in step.iter_mut().zip(high.0.iter().zip(m)) {
            *st = st.max((hk - mk).abs());
        }
    }
    let seam = if near_min { "p_min" } else { "p_required" };
    let one = |k: usize, plain: T| {
        let mut sides = [[0.0; 5]; 3];
        for (slot, reg) in sides.iter_mut().zip(regions.iter().take(count)) {
            *slot = pick(*reg).1.get(k).copied().unwrap_or([0.0; 5]);
        }
        let used = sides.get(..count).unwrap_or(&[]);
        combine(plain, &s, &r, used, at(&step, k), seam, full)
    };
    pair(one(0, pa), one(1, pb))
}

/// Gives the pressure-driven demand and its slope for measured inputs, with the standard
/// deviation of each.
///
/// Same as [`pressure_demand`], with one [`Measured`] for each input in the same order. The
/// value has the bits of the plain result. Near `p_min` or `p_required` the demand has a corner
/// (warning `near_limit`); the slope output is unavailable where it jumps.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty.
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
/// use ricemath_fluid_network::{Measured, pressure_demand_u};
/// let e = Measured::exact;
/// // Test numbers: halfway between the limits.
/// let [q, _] = pressure_demand_u(
///     e(0.01_f64),
///     e(0.0),
///     e(20.0),
///     Measured::new(10.0, 0.5).unwrap(),
///     e(1.0),
/// )
/// .unwrap();
/// assert!(q.available().unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Use [`pressure_demand_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`pressure_demand`]: the plain call.
/// # References
/// - Same method as `pressure_demand`.
pub fn pressure_demand_u<T: Float>(
    required: Measured<T>,
    p_min: Measured<T>,
    p_required: Measured<T>,
    pressure: Measured<T>,
    exponent: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [
        required.value(),
        p_min.value(),
        p_required.value(),
        pressure.value(),
        exponent.value(),
    ];
    let sd = [
        required.std_dev(),
        p_min.std_dev(),
        p_required.std_dev(),
        pressure.std_dev(),
        exponent.std_dev(),
    ];
    Ok(pair_u(demand_core(x, sd, None, false)?))
}

/// Gives the pressure-driven demand and its slope with the full gradient and a correlation
/// matrix.
///
/// The arrays are in the order of [`pressure_demand`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`pressure_demand_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pressure_demand_propagate;
/// // Test numbers.
/// let [q, _] =
///     pressure_demand_propagate([0.01_f64, 0.0, 20.0, 10.0, 1.0], [0.0, 0.0, 0.0, 0.5, 0.0], None)
///         .unwrap();
/// assert!(q.available().unwrap().gradient[3] > 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`pressure_demand_u`].
///
/// # See also
///
/// - [`pressure_demand_u`]: one measured number for each input.
/// # References
/// - Same method as `pressure_demand`.
pub fn pressure_demand_propagate<T: Float>(
    x: [T; 5],
    std_dev: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
) -> Result<[Output<Propagated<T, 5>>; 2], UncertainError> {
    demand_core(x, std_dev, corr, true)
}
