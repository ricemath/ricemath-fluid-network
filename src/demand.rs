//! Pressure-dependent outflows: the flow of an emitter (`q = C p^gamma`) and the
//! pressure-driven demand of a junction, each with its derivative by the pressure head.
//!
//! Status: implemented. Row `EMITTERS-AND-PRESSURE-DEMAND` writes this module and its test file
//! `tests/demand.rs`, and sets `status: implemented` in `spec/demand.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes). Pressures are pressure heads (m), flows in
//! m^3/s.
//!
//! ```text
//! pub fn emitter_flow<T: Float>(coefficient: T, exponent: T, pressure: T)
//!     -> Result<[T; 2], Error>
//! pub fn pressure_demand<T: Float>(required: T, p_min: T, p_required: T, pressure: T,
//!     exponent: T) -> Result<[T; 2], Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/demand.yaml` | `emitter_flow`, `pressure_demand` | `values.tsv emitter_flow`, `pressure_demand` |
//!
//! Input rules (checked first, in the order of the signature): `coefficient`, `required`
//! finite and not less than 0; `exponent` finite and greater than 0; `p_min`, `p_required`,
//! `pressure` finite; `p_required > p_min` (else `InvalidInput` `p_required`). The error
//! names the argument. A result that is not finite: `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `emitter`, `pressure_demand`):
//!
//! ```text
//! emitter: pressure <= 0: [0, 0]; else t = powf(p, exponent - 1);
//!   [coefficient * (t * p), exponent * coefficient * t]
//! pressure demand: p <= p_min: [0, 0]; p >= p_required: [required, 0];
//!   else w = p_required - p_min; x = (p - p_min) / w; t = powf(x, exponent - 1);
//!   [required * (t * x), exponent * required * t / w]
//! ```

use crate::error::{Error, check_finite, check_non_negative, check_positive, invalid, values};
use crate::float::Float;

/// Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given
/// pressure. The flow grows with the pressure and has no upper limit.
///
/// The flow of an emitter and its derivative by the pressure head: `[q, dq/dp]`.
///
/// `q = coefficient * pressure^exponent` when `pressure > 0`, and `q = 0` when
/// `pressure <= 0`. The slope is `exponent * coefficient * pressure^(exponent - 1)` when
/// `pressure > 0`, and `0` otherwise. With `t = pressure^(exponent - 1)` the value is
/// `coefficient * (t * pressure)` and the slope is `exponent * coefficient * t`.
/// Pressures are pressure heads (m); flows are m^3/s.
///
/// # Usage
///
/// For an outlet with no flow cap; for a capped demand use [`pressure_demand`].
/// `coefficient` >= 0 (m^3/s at 1 m of head); `exponent` > 0; `pressure` is a finite head in m.
/// Do not pass pressure in Pa. A pressure <= 0 gives zero flow and slope.
///
/// # Errors
///
/// [`Error::InvalidInput`] `coefficient` when it is not finite and not less than 0;
/// `exponent` when it is not finite and greater than 0; `pressure` when it is not finite.
/// [`Error::NoValue`] when a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::emitter_flow;
/// // Test numbers: 0.001 * 25^0.5 = 0.005 m^3/s.
/// let [q, slope] = emitter_flow(0.001_f64, 0.5, 25.0).unwrap();
/// assert!((q - 0.005).abs() < 1e-15);
/// assert!((slope - 0.0001).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// For a tap that gives its full demand at good pressure, use [`pressure_demand`]. You can use
/// the flow as the demand of a junction in the network that you give to
/// [`gga_solve`](crate::gga::gga_solve).
///
/// # See also
///
/// - [`pressure_demand`]: zero below a minimum, capped at the required demand.
pub fn emitter_flow<T: Float>(coefficient: T, exponent: T, pressure: T) -> Result<[T; 2], Error> {
    check_non_negative("coefficient", coefficient)?;
    check_positive("exponent", exponent)?;
    check_finite("pressure", pressure)?;
    if pressure <= T::ZERO {
        return values([T::ZERO, T::ZERO]);
    }
    let t = pressure.powf(exponent - T::ONE);
    values([coefficient * (t * pressure), exponent * coefficient * t])
}

/// Tells you how much water a node can give when the pressure is low. The node gives nothing at
/// or below a minimum pressure. It gives the full demand at or above a required pressure.
///
/// The pressure-driven demand of a junction and its derivative: `[q, dq/dp]`.
///
/// `q = 0` when `pressure <= p_min`, `q = required` when `pressure >= p_required`, and
/// between the limits `q = required * x^exponent` with
/// `x = (pressure - p_min) / (p_required - p_min)`. The slope is `0` outside the open
/// interval and `exponent * required * x^(exponent - 1) / (p_required - p_min)` inside.
/// With `w = p_required - p_min` and `t = x^(exponent - 1)` the value is
/// `required * (t * x)` and the slope is `exponent * required * t / w`. Pressures are
/// pressure heads (m); flows are m^3/s.
///
/// # Usage
///
/// For a demand that falls at low pressure; for an uncapped outlet use [`emitter_flow`].
/// `required` in m^3/s (>= 0); `p_min`, `p_required`, `pressure` are finite heads in m.
/// `p_required` > `p_min`; `exponent` > 0. Mind the order: `pressure` is the fourth argument.
///
/// # Errors
///
/// [`Error::InvalidInput`] `required` when it is not finite and not less than 0;
/// `p_min`, `p_required` or `pressure` when it is not finite; `p_required` when it is not
/// greater than `p_min`; `exponent` when it is not finite and greater than 0.
/// [`Error::NoValue`] when a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pressure_demand;
/// // Test numbers: halfway between the limits with exponent 1.
/// let [q, slope] = pressure_demand(0.01_f64, 0.0, 20.0, 10.0, 1.0).unwrap();
/// assert!((q - 0.005).abs() < 1e-15);
/// assert!((slope - 0.0005).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// For a flow that has no upper limit, use [`emitter_flow`]. The flow can be the demand of a
/// junction in the network that you give to [`gga_solve`](crate::gga::gga_solve).
///
/// # See also
///
/// - [`emitter_flow`]: no cap on the flow.
pub fn pressure_demand<T: Float>(
    required: T,
    p_min: T,
    p_required: T,
    pressure: T,
    exponent: T,
) -> Result<[T; 2], Error> {
    check_non_negative("required", required)?;
    check_finite("p_min", p_min)?;
    check_finite("p_required", p_required)?;
    if p_required <= p_min {
        return Err(invalid("p_required", "must be greater than p_min"));
    }
    check_finite("pressure", pressure)?;
    check_positive("exponent", exponent)?;
    if pressure <= p_min {
        return values([T::ZERO, T::ZERO]);
    }
    if pressure >= p_required {
        return values([required, T::ZERO]);
    }
    let w = p_required - p_min;
    let x = (pressure - p_min) / w;
    let t = x.powf(exponent - T::ONE);
    values([required * (t * x), exponent * required * t / w])
}

use crate::uncertain::{NO_LIMIT, Measured, Output, Propagated, Uncertain, UncertainError};
use crate::uncertain::{combine, corr_f64, diff_sd, lg, mul, pair, pair_u, pw, specs};

const EMITTER_NAMES: [&str; 3] = ["coefficient", "exponent", "pressure"];
const DEMAND_NAMES: [&str; 5] = ["required", "p_min", "p_required", "pressure", "exponent"];

/// Values and gradients of the emitter above the seam (pressure >= 0), in `f64`.
fn emitter_right(c: f64, g: f64, p: f64) -> ([f64; 2], [[f64; 3]; 2]) {
    let t = pw(p, g - 1.0);
    let s = mul(mul(g, c), t);
    let q = if p == 0.0 { 0.0 } else { c * (t * p) };
    let dq = [
        if p == 0.0 { 0.0 } else { pw(p, g) },
        mul(q, lg(p)),
        s,
    ];
    let ds = [
        mul(g, t),
        mul(mul(c, t), 1.0 + g * lg(p)),
        mul(mul(g * (g - 1.0), c), pw(p, g - 2.0)),
    ];
    ([q, s], [dq, ds])
}

fn emitter_core<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<[Output<Propagated<T, 3>>; 2], UncertainError> {
    let plain = emitter_flow(x[0], x[1], x[2])?;
    let s = specs(EMITTER_NAMES, &x, &sd, [0.0, 0.0, NO_LIMIT])?;
    let r = corr_f64(corr)?;
    let p = s[2].x;
    let near = s[2].u > 0.0 && p.abs() <= 2.0 * s[2].u;
    let (nominal, _) = if p > 0.0 {
        emitter_right(s[0].x, s[1].x, p)
    } else {
        ([0.0; 2], [[0.0; 3]; 2])
    };
    let _ = nominal;
    let (right_vals, right_grads) = if p > 0.0 {
        emitter_right(s[0].x, s[1].x, p)
    } else {
        ([0.0; 2], [[0.0; 3]; 2])
    };
    let (seam_vals, seam_grads) = emitter_right(s[0].x, s[1].x, 0.0);
    let _ = right_vals;
    let mut out = [None, None];
    for k in 0..2 {
        let nominal_grad = right_grads[k];
        let o = if near {
            let other = if p > 0.0 { [0.0; 3] } else { seam_grads[k] };
            combine(
                plain[k],
                &s,
                &r,
                &[nominal_grad, other],
                seam_vals[k].abs(),
                "pressure",
                full,
            )
        } else {
            combine(plain[k], &s, &r, &[nominal_grad], 0.0, "pressure", full)
        };
        out[k] = Some(o);
    }
    match out {
        [Some(a), Some(b)] => pair(a, b),
        _ => Err(UncertainError::NoOutput {
            reason: "no output",
        }),
    }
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
pub fn emitter_flow_u<T: Float>(
    coefficient: Measured<T>,
    exponent: Measured<T>,
    pressure: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [coefficient.value, exponent.value, pressure.value];
    let sd = [coefficient.std_dev, exponent.std_dev, pressure.std_dev];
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
    let t = pw(x, g - 1.0);
    let q = mul(r, mul(t, x));
    let s = mul(mul(g, r), t) / w;
    let dx = [0.0, (x - 1.0) / w, -x / w, 1.0 / w, 0.0];
    let dw = [0.0, 1.0 / (w * w), -1.0 / (w * w), 0.0, 0.0];
    let lx = lg(x);
    let t2 = pw(x, g - 2.0);
    let mut gq = [0.0; 5];
    let mut gs = [0.0; 5];
    for z in 0..5 {
        gq[z] = mul(mul(g, r), mul(t, dx[z]));
        gs[z] = mul(mul(g * (g - 1.0), r), mul(t2, dx[z])) / w + mul(mul(g, r), mul(t, dw[z]));
    }
    gq[0] += pw(x, g);
    gq[4] += mul(q, lx);
    gs[0] += mul(g, t) / w;
    gs[4] += mul(mul(r, t) / w, 1.0 + g * lx);
    ([q, s], [gq, gs])
}

fn demand_core<T: Float>(
    x: [T; 5],
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    full: bool,
) -> Result<[Output<Propagated<T, 5>>; 2], UncertainError> {
    let plain = pressure_demand(x[0], x[1], x[2], x[3], x[4])?;
    let s = specs(DEMAND_NAMES, &x, &sd, [0.0, NO_LIMIT, NO_LIMIT, NO_LIMIT, 0.0])?;
    let r = corr_f64(corr)?;
    let (req, pmin, pre, p, g) = (s[0].x, s[1].x, s[2].x, s[3].x, s[4].x);
    let near_min = {
        let sdm = diff_sd(&s, &r, 3, 1);
        sdm > 0.0 && (p - pmin).abs() <= 2.0 * sdm
    };
    let near_max = {
        let sdm = diff_sd(&s, &r, 3, 2);
        sdm > 0.0 && (p - pre).abs() <= 2.0 * sdm
    };
    let low = ([0.0; 2], [[0.0; 5]; 2]);
    let mut high_g = [[0.0; 5]; 2];
    high_g[0][0] = 1.0;
    let high = ([req, 0.0], high_g);
    let pm = p.max(pmin).min(pre);
    let mid = demand_mid(req, g, pmin, pre, pm);
    // region order: nominal first, then the others that a seam brings near
    let nominal = if p <= pmin {
        0
    } else if p >= pre {
        2
    } else {
        1
    };
    let mut regions = [0_usize; 3];
    let mut count = 0;
    regions[0] = nominal;
    count += 1;
    for (k, want) in [(0, near_min), (1, near_min || near_max), (2, near_max)] {
        if want && k != nominal {
            regions[count] = k;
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
        for k in 0..2 {
            step[k] = step[k].max(m[k].abs());
        }
    }
    if near_max {
        let m = demand_mid(req, g, pmin, pre, pre).0;
        for k in 0..2 {
            step[k] = step[k].max((high.0[k] - m[k]).abs());
        }
    }
    let mut out = [None, None];
    for k in 0..2 {
        let mut sides = [[0.0; 5]; 3];
        for (i, reg) in regions.iter().take(count).enumerate() {
            sides[i] = pick(*reg).1[k];
        }
        let seam = if near_min { "p_min" } else { "p_required" };
        out[k] = Some(combine(plain[k], &s, &r, &sides[..count], step[k], seam, full));
    }
    match out {
        [Some(a), Some(b)] => pair(a, b),
        _ => Err(UncertainError::NoOutput {
            reason: "no output",
        }),
    }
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
pub fn pressure_demand_u<T: Float>(
    required: Measured<T>,
    p_min: Measured<T>,
    p_required: Measured<T>,
    pressure: Measured<T>,
    exponent: Measured<T>,
) -> Result<[Output<Uncertain<T>>; 2], UncertainError> {
    let x = [
        required.value,
        p_min.value,
        p_required.value,
        pressure.value,
        exponent.value,
    ];
    let sd = [
        required.std_dev,
        p_min.std_dev,
        p_required.std_dev,
        pressure.std_dev,
        exponent.std_dev,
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
pub fn pressure_demand_propagate<T: Float>(
    x: [T; 5],
    std_dev: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
) -> Result<[Output<Propagated<T, 5>>; 2], UncertainError> {
    demand_core(x, std_dev, corr, true)
}
