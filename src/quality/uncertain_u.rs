//! The `_u` and `_propagate` forms of the functions of this module (re-exported by the module).

use super::wall_rate_first_order;
use super::{Float, bulk_decay, pipe_step_outlet_lag, pipe_travel_time, tank_cmix_step};

use crate::uncertain::{Measured, NO_LIMIT, Propagated, Uncertain, UncertainError, Warning};
use crate::uncertain::{at, combine, corr_f64, single, specs};

/// The result of one output with one side.
fn one<T: Float, const N: usize>(
    plain: T,
    s: &[crate::uncertain::Spec; N],
    r: &[[f64; N]; N],
    sides: &[[f64; N]],
    step: f64,
    seam: &'static str,
    full: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    single(combine(plain, s, r, sides, step, seam, full))
}

fn core_bulk_decay<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let c = bulk_decay(x[0], x[1], x[2])?;
    let s = specs(["c0", "k", "time"], &x, &sd, [0.0, NO_LIMIT, 0.0])?;
    let r = corr_f64(corr)?;
    let (k, t, cv) = (at(&s, 1).x, at(&s, 2).x, c.to_f64());
    let g = [<f64 as Float>::exp(-(k * t)), -(t * cv), -(k * cv)];
    one(c, &s, &r, &[g], 0.0, "time", full)
}

fn core_wall_rate_first_order<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let v = wall_rate_first_order(x[0], x[1], x[2])?;
    let s = specs(["kw", "kf", "radius"], &x, &sd, [0.0, 0.0, 0.0])?;
    let r = corr_f64(corr)?;
    let (kw, kf, rad) = (at(&s, 0).x, at(&s, 1).x, at(&s, 2).x);
    let sum = kw + kf;
    let g = [
        2.0 * kf * kf / (rad * sum * sum),
        2.0 * kw * kw / (rad * sum * sum),
        -v.to_f64() / rad,
    ];
    one(v, &s, &r, &[g], 0.0, "kw", full)
}

fn core_pipe_travel_time<T: Float>(
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let v = pipe_travel_time(x[0], x[1], x[2])?;
    let s = specs(["length", "diameter", "flow"], &x, &sd, [0.0, 0.0, 0.0])?;
    let r = corr_f64(corr)?;
    let t = v.to_f64();
    let g = [t / at(&s, 0).x, 2.0 * t / at(&s, 1).x, -t / at(&s, 2).x];
    one(v, &s, &r, &[g], 0.0, "length", full)
}

fn core_pipe_step_outlet_lag<T: Float>(
    x: [T; 5],
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = pipe_step_outlet_lag(x[0], x[1], x[2], x[3], x[4])?;
    let s = specs(
        ["c_old", "c_new", "k", "travel_time", "time"],
        &x,
        &sd,
        [0.0, 0.0, NO_LIMIT, 0.0, 0.0],
    )?;
    let r = corr_f64(corr)?;
    let (co, cn, k, tt, t) = (
        at(&s, 0).x,
        at(&s, 1).x,
        at(&s, 2).x,
        at(&s, 3).x,
        at(&s, 4).x,
    );
    let ex = |a: f64| <f64 as Float>::exp(-(k * a));
    // Before the front arrives (time < travel_time) and after it.
    let left = [ex(t), 0.0, -(t * co * ex(t)), 0.0, -(k * co * ex(t))];
    let right = [0.0, ex(tt), -(tt * cn * ex(tt)), -(k * cn * ex(tt)), 0.0];
    // The quantity that decides the branch is d = time - travel_time.
    let (u3, u4) = (at(&s, 3).u, at(&s, 4).u);
    let var_d = u3 * u3 + u4 * u4 - 2.0 * u3 * u4 * r.get(3).map_or(0.0, |row| at(row, 4));
    let sd_d = <f64 as Float>::sqrt(if var_d > 0.0 { var_d } else { 0.0 });
    let d = t - tt;
    let near = sd_d > 0.0 && d.abs() <= 2.0 * sd_d;
    let (here, other) = if t < tt { (left, right) } else { (right, left) };
    if near {
        let step = (cn - co).abs() * ex(tt);
        one(v, &s, &r, &[here, other], step, "time", full)
    } else {
        one(v, &s, &r, &[here], 0.0, "time", full)
    }
}

/// Gradient of `c_in + (conc - c_in) exp(-B w(x))` in the order of `tank_cmix_step`.
///
/// `B = inflow dt / V`, `x = (inflow - outflow) dt / V` and `w(x) = ln(1 + x) / x`. The formula
/// is analytic across `inflow = outflow`, where `w(0) = 1`.
fn cmix_gradient(p: [f64; 6]) -> [f64; 6] {
    let [v, conc, c_in, inflow, outflow, dt] = p;
    let net = inflow - outflow;
    let xx = net * dt / v;
    let w = if xx.abs() < 1e-4 {
        1.0 - xx / 2.0 + xx * xx / 3.0 - xx * xx * xx / 4.0
    } else {
        <f64 as Float>::ln_1p(xx) / xx
    };
    let dw = if xx.abs() < 1e-4 {
        -0.5 + 2.0 * xx / 3.0 - 0.75 * xx * xx
    } else {
        (xx / (1.0 + xx) - <f64 as Float>::ln_1p(xx)) / (xx * xx)
    };
    let b = inflow * dt / v;
    let ratio = <f64 as Float>::exp(-(b * w));
    // d(ratio) = -ratio (w dB + B w' dx)
    let d_ratio = |db: f64, dx: f64| -(ratio * (w * db + b * dw * dx));
    let dr = [
        d_ratio(-b / v, -xx / v),
        0.0,
        0.0,
        d_ratio(dt / v, dt / v),
        d_ratio(0.0, -dt / v),
        d_ratio(inflow / v, net / v),
    ];
    let diff = conc - c_in;
    [
        diff * dr[0],
        ratio,
        1.0 - ratio,
        diff * dr[3],
        diff * dr[4],
        diff * dr[5],
    ]
}

fn core_tank_cmix_step<T: Float>(
    x: [T; 6],
    sd: [T; 6],
    corr: Option<&[[T; 6]; 6]>,
    full: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let v = tank_cmix_step(x[0], x[1], x[2], x[3], x[4], x[5])?;
    let s = specs(
        ["volume", "conc", "c_in", "inflow", "outflow", "dt"],
        &x,
        &sd,
        [0.0; 6],
    )?;
    let r = corr_f64(corr)?;
    let mut p = [0.0; 6];
    for (i, e) in p.iter_mut().enumerate() {
        *e = at(&s, i).x;
    }
    let g = cmix_gradient(p);
    let mut out = one(v, &s, &r, &[g], 0.0, "inflow", full)?;
    // The code changes its branch at inflow = outflow; the value has no step there.
    let (u3, u4) = (at(&s, 3).u, at(&s, 4).u);
    let var_n = u3 * u3 + u4 * u4 - 2.0 * u3 * u4 * r.get(3).map_or(0.0, |row| at(row, 4));
    let sd_n = <f64 as Float>::sqrt(if var_n > 0.0 { var_n } else { 0.0 });
    if sd_n > 0.0 && (p[3] - p[4]).abs() <= 2.0 * sd_n && out.warning.is_none() {
        out.warning = Some(Warning::NearLimit { input: "inflow" });
    }
    Ok(out)
}

/// Gives the concentration after bulk decay for measured inputs, with its standard deviation.
///
/// Same as [`bulk_decay`], with one [`Measured`] for each input in the same order.
/// The value has the bits of the plain result.
/// A concentration or time near 0 gives the warning `near_limit`.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, [`UncertainError::NoOutput`]
/// when the output is not available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, quality::bulk_decay_u};
/// // Test numbers.
/// let r = bulk_decay_u(Measured::exact(2.0_f64), Measured::exact(0.001_f64), Measured::exact(600.0_f64), ).unwrap();
/// assert!(r.std_dev == 0.0);
/// ```
///
/// # How it fits
///
/// Use [`bulk_decay_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`bulk_decay`]: the plain call.
/// # References
/// - Same method as `bulk_decay`.
pub fn bulk_decay_u<T: Float>(
    c0: Measured<T>,
    k: Measured<T>,
    time: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [c0.value(), k.value(), time.value()];
    let sd = [c0.std_dev(), k.std_dev(), time.std_dev()];
    let p = core_bulk_decay(x, sd, None, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the same result as [`bulk_decay_u`], with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`bulk_decay`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`bulk_decay_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::quality::bulk_decay_propagate;
/// // Test numbers.
/// let r = bulk_decay_propagate([2.0_f64, 0.001_f64, 600.0_f64, ], [0.0; 3], None).unwrap();
/// assert!(r.std_dev == 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`bulk_decay_u`].
///
/// # See also
///
/// - [`bulk_decay`]: the plain call.
/// # References
/// - Same method as `bulk_decay`.
pub fn bulk_decay_propagate<T: Float>(
    x: [T; 3],
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    core_bulk_decay(x, std_dev, corr, true)
}

/// Gives the first-order wall rate for measured inputs, with its standard deviation.
///
/// Same as [`wall_rate_first_order`], with one [`Measured`] for each input in the same order.
/// The value has the bits of the plain result.
/// An input near its lower limit gives the warning `near_limit`.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, [`UncertainError::NoOutput`]
/// when the output is not available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, quality::wall_rate_first_order_u};
/// // Test numbers.
/// let r = wall_rate_first_order_u(Measured::exact(0.0001_f64), Measured::exact(0.0002_f64), Measured::exact(0.05_f64), ).unwrap();
/// assert!(r.std_dev == 0.0);
/// ```
///
/// # How it fits
///
/// Use [`wall_rate_first_order_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`wall_rate_first_order`]: the plain call.
/// # References
/// - Same method as `wall_rate_first_order`.
pub fn wall_rate_first_order_u<T: Float>(
    kw: Measured<T>,
    kf: Measured<T>,
    radius: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [kw.value(), kf.value(), radius.value()];
    let sd = [kw.std_dev(), kf.std_dev(), radius.std_dev()];
    let p = core_wall_rate_first_order(x, sd, None, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the same result as [`wall_rate_first_order_u`], with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`wall_rate_first_order`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`wall_rate_first_order_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::quality::wall_rate_first_order_propagate;
/// // Test numbers.
/// let r = wall_rate_first_order_propagate([0.0001_f64, 0.0002_f64, 0.05_f64, ], [0.0; 3], None).unwrap();
/// assert!(r.std_dev == 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`wall_rate_first_order_u`].
///
/// # See also
///
/// - [`wall_rate_first_order`]: the plain call.
/// # References
/// - Same method as `wall_rate_first_order`.
pub fn wall_rate_first_order_propagate<T: Float>(
    x: [T; 3],
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    core_wall_rate_first_order(x, std_dev, corr, true)
}

/// Gives the travel time in a pipe for measured inputs, with its standard deviation.
///
/// Same as [`pipe_travel_time`], with one [`Measured`] for each input in the same order.
/// The value has the bits of the plain result.
/// An input near its lower limit gives the warning `near_limit`.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, [`UncertainError::NoOutput`]
/// when the output is not available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, quality::pipe_travel_time_u};
/// // Test numbers.
/// let r = pipe_travel_time_u(Measured::exact(1000.0_f64), Measured::exact(0.3_f64), Measured::exact(0.05_f64), ).unwrap();
/// assert!(r.std_dev == 0.0);
/// ```
///
/// # How it fits
///
/// Use [`pipe_travel_time_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`pipe_travel_time`]: the plain call.
/// # References
/// - Same method as `pipe_travel_time`.
pub fn pipe_travel_time_u<T: Float>(
    length: Measured<T>,
    diameter: Measured<T>,
    flow: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [length.value(), diameter.value(), flow.value()];
    let sd = [length.std_dev(), diameter.std_dev(), flow.std_dev()];
    let p = core_pipe_travel_time(x, sd, None, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the same result as [`pipe_travel_time_u`], with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`pipe_travel_time`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`pipe_travel_time_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::quality::pipe_travel_time_propagate;
/// // Test numbers.
/// let r = pipe_travel_time_propagate([1000.0_f64, 0.3_f64, 0.05_f64, ], [0.0; 3], None).unwrap();
/// assert!(r.std_dev == 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`pipe_travel_time_u`].
///
/// # See also
///
/// - [`pipe_travel_time`]: the plain call.
/// # References
/// - Same method as `pipe_travel_time`.
pub fn pipe_travel_time_propagate<T: Float>(
    x: [T; 3],
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    core_pipe_travel_time(x, std_dev, corr, true)
}

/// Gives the outlet concentration of a pipe step for measured inputs, with its standard deviation.
///
/// Same as [`pipe_step_outlet_lag`], with one [`Measured`] for each input in the same order.
/// The value has the bits of the plain result.
/// Within 2 standard deviations of `time = travel_time` the formula jumps unless `c_old` and `c_new` agree: a small step gives the warning `near_limit`, a large step gives an error.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, [`UncertainError::NoOutput`]
/// when the output is not available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, quality::pipe_step_outlet_lag_u};
/// // Test numbers.
/// let r = pipe_step_outlet_lag_u(Measured::exact(2.0_f64), Measured::exact(1.0_f64), Measured::exact(0.00001_f64), Measured::exact(100.0_f64), Measured::exact(50.0_f64), ).unwrap();
/// assert!(r.std_dev == 0.0);
/// ```
///
/// # How it fits
///
/// Use [`pipe_step_outlet_lag_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`pipe_step_outlet_lag`]: the plain call.
/// # References
/// - Same method as `pipe_step_outlet_lag`.
pub fn pipe_step_outlet_lag_u<T: Float>(
    c_old: Measured<T>,
    c_new: Measured<T>,
    k: Measured<T>,
    travel_time: Measured<T>,
    time: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [
        c_old.value(),
        c_new.value(),
        k.value(),
        travel_time.value(),
        time.value(),
    ];
    let sd = [
        c_old.std_dev(),
        c_new.std_dev(),
        k.std_dev(),
        travel_time.std_dev(),
        time.std_dev(),
    ];
    let p = core_pipe_step_outlet_lag(x, sd, None, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the same result as [`pipe_step_outlet_lag_u`], with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`pipe_step_outlet_lag`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`pipe_step_outlet_lag_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::quality::pipe_step_outlet_lag_propagate;
/// // Test numbers.
/// let r = pipe_step_outlet_lag_propagate([2.0_f64, 1.0_f64, 0.00001_f64, 100.0_f64, 50.0_f64, ], [0.0; 5], None).unwrap();
/// assert!(r.std_dev == 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`pipe_step_outlet_lag_u`].
///
/// # See also
///
/// - [`pipe_step_outlet_lag`]: the plain call.
/// # References
/// - Same method as `pipe_step_outlet_lag`.
pub fn pipe_step_outlet_lag_propagate<T: Float>(
    x: [T; 5],
    std_dev: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    core_pipe_step_outlet_lag(x, std_dev, corr, true)
}

/// Gives the concentration of a mixed tank after one step for measured inputs, with its standard deviation.
///
/// Same as [`tank_cmix_step`], with one [`Measured`] for each input in the same order.
/// The value has the bits of the plain result.
/// Near equal inflow and outflow the branch of the formula changes with no step in the value: the result has the warning `near_limit`.
///
/// # Usage
///
/// Pass `Measured::exact(v)` for an input that has no uncertainty.
///
/// # Errors
///
/// [`UncertainError::Plain`] for an input that the plain call refuses,
/// [`UncertainError::InvalidStdDev`] for a bad `std_dev`, [`UncertainError::NoOutput`]
/// when the output is not available.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{Measured, quality::tank_cmix_step_u};
/// // Test numbers.
/// let r = tank_cmix_step_u(Measured::exact(100.0_f64), Measured::exact(1.0_f64), Measured::exact(2.0_f64), Measured::exact(0.5_f64), Measured::exact(0.3_f64), Measured::exact(60.0_f64), ).unwrap();
/// assert!(r.std_dev == 0.0);
/// ```
///
/// # How it fits
///
/// Use [`tank_cmix_step_propagate`] for a correlation matrix and the gradient.
///
/// # See also
///
/// - [`tank_cmix_step`]: the plain call.
/// # References
/// - Same method as `tank_cmix_step`.
pub fn tank_cmix_step_u<T: Float>(
    volume: Measured<T>,
    conc: Measured<T>,
    c_in: Measured<T>,
    inflow: Measured<T>,
    outflow: Measured<T>,
    dt: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [
        volume.value(),
        conc.value(),
        c_in.value(),
        inflow.value(),
        outflow.value(),
        dt.value(),
    ];
    let sd = [
        volume.std_dev(),
        conc.std_dev(),
        c_in.std_dev(),
        inflow.std_dev(),
        outflow.std_dev(),
        dt.std_dev(),
    ];
    let p = core_tank_cmix_step(x, sd, None, false)?;
    Ok(Uncertain {
        value: p.value,
        std_dev: p.std_dev,
        warning: p.warning,
    })
}

/// Gives the same result as [`tank_cmix_step_u`], with the full gradient and a correlation matrix.
///
/// The arrays are in the order of [`tank_cmix_step`].
///
/// # Usage
///
/// The gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// As [`tank_cmix_step_u`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::quality::tank_cmix_step_propagate;
/// // Test numbers.
/// let r = tank_cmix_step_propagate([100.0_f64, 1.0_f64, 2.0_f64, 0.5_f64, 0.3_f64, 60.0_f64, ], [0.0; 6], None).unwrap();
/// assert!(r.std_dev == 0.0);
/// ```
///
/// # How it fits
///
/// It is the lower-level form of [`tank_cmix_step_u`].
///
/// # See also
///
/// - [`tank_cmix_step`]: the plain call.
/// # References
/// - Same method as `tank_cmix_step`.
pub fn tank_cmix_step_propagate<T: Float>(
    x: [T; 6],
    std_dev: [T; 6],
    corr: Option<&[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    core_tank_cmix_step(x, std_dev, corr, true)
}

/// Flow-weighted mixing with independent uncertainty in each flow and concentration.
///
/// # Usage
/// Provide caller storage `work` for at least `2 * flows.len()` plain values.
/// The storage is overwritten with nominal inputs. No allocation is used.
/// Precision: derivatives `(c_i - mix) / total` and `q_i / total` are evaluated in f64;
/// their independent contributions are accumulated with hypot and rounded once.
/// The nominal result is the native plain call, bit for bit.
///
/// # Errors
/// The plain input errors, insufficient work storage, or an unavailable non-finite uncertainty.
/// A warning marks a measured input whose two-standard-deviation interval reaches zero.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{Measured, quality::node_mix_u};
/// let mut work = [0.0_f64; 2];
/// let out = node_mix_u(&[Measured::exact(1.0)],
///     &[Measured::new(10.0, 0.1).unwrap()], &mut work).unwrap();
/// assert_eq!(out.value, 10.0);
/// assert_eq!(out.std_dev, 0.1);
/// ```
///
/// # See also
/// [`super::node_mix`]: the plain mixing function.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/quality.md#node_mix_u`
pub fn node_mix_u<T: Float>(
    flows: &[Measured<T>],
    concs: &[Measured<T>],
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    if flows.is_empty() || flows.len() != concs.len() {
        return Err(crate::error::invalid("flows", "length differs from concs or is zero").into());
    }
    if work.len() / 2 < flows.len() {
        return Err(crate::error::invalid("work", "must hold two values per inflow").into());
    }
    let (q, rest) = work.split_at_mut(flows.len());
    let c = rest
        .get_mut(..concs.len())
        .ok_or_else(|| crate::error::invalid("work", "too short"))?;
    for ((qv, cv), (qm, cm)) in q.iter_mut().zip(c.iter_mut()).zip(flows.iter().zip(concs)) {
        *qv = qm.value();
        *cv = cm.value();
    }
    let value = super::node_mix(q, c)?;
    let total = q.iter().fold(0.0, |sum, v| sum + v.to_f64());
    let mass = q
        .iter()
        .zip(c.iter())
        .fold(0.0, |sum, (qv, cv)| sum + qv.to_f64() * cv.to_f64());
    let mix = mass / total;
    let mut sd = 0.0;
    let mut warning = None;
    for (qm, cm) in flows.iter().zip(concs) {
        let qu = qm.std_dev().to_f64();
        let cu = cm.std_dev().to_f64();
        if qu > 0.0 {
            sd = libm::hypot(sd, (cm.value().to_f64() - mix) / total * qu);
        }
        if cu > 0.0 {
            sd = libm::hypot(sd, qm.value().to_f64() / total * cu);
        }
        if warning.is_none() && qu > 0.0 && qm.value().to_f64() - 2.0 * qu <= 0.0 {
            warning = Some(Warning::NearLimit { input: "flow" });
        }
        if warning.is_none() && cu > 0.0 && cm.value().to_f64() - 2.0 * cu <= 0.0 {
            warning = Some(Warning::NearLimit { input: "conc" });
        }
    }
    let std_dev = T::from_f64(sd);
    if !std_dev.is_finite() {
        return Err(UncertainError::NoOutput {
            reason: "the standard deviation is not finite",
        });
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}
