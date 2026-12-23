//! The `_u` and `_propagate` forms of the functions of this module (re-exported by the module).

use super::wall_rate_first_order;
use super::{Float, bulk_decay, pipe_step_outlet_lag, pipe_travel_time, tank_cmix_step};

use crate::uncertain::{Measured, NO_LIMIT, Propagated, Uncertain, UncertainError, Warning};
use crate::uncertain::{at, combine, corr_f64, single, specs};

/// Writes the `_u` and `_propagate` functions of one plain function with a core.
macro_rules! u_forms {
    ($plain:ident, $u:ident, $prop:ident, $core:ident, $n:literal, [$($a:ident),+], $summary:literal,
     $extra:literal, ($($ex:literal),+)) => {
        #[doc = $summary]
        ///
        #[doc = concat!("Same as [`", stringify!($plain), "`], with one [`Measured`] for each input in the same order.")]
        /// The value has the bits of the plain result.
        #[doc = $extra]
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
        #[doc = concat!("use ricemath_fluid_network::{Measured, quality::", stringify!($u), "};")]
        /// // Test numbers.
        #[doc = concat!("let r = ", stringify!($u), "(", $(concat!("Measured::exact(", $ex, "_f64), "),)+ ").unwrap();")]
        /// assert!(r.std_dev == 0.0);
        /// ```
        ///
        /// # How it fits
        ///
        #[doc = concat!("Use [`", stringify!($prop), "`] for a correlation matrix and the gradient.")]
        ///
        /// # See also
        ///
        #[doc = concat!("- [`", stringify!($plain), "`]: the plain call.")]
        pub fn $u<T: Float>($($a: Measured<T>),+) -> Result<Uncertain<T>, UncertainError> {
            let x = [$($a.value),+];
            let sd = [$($a.std_dev),+];
            let p = $core(x, sd, None, false)?;
            Ok(Uncertain {
                value: p.value,
                std_dev: p.std_dev,
                warning: p.warning,
            })
        }

        #[doc = concat!("Gives the same result as [`", stringify!($u), "`], with the full gradient and a correlation matrix.")]
        ///
        #[doc = concat!("The arrays are in the order of [`", stringify!($plain), "`].")]
        ///
        /// # Usage
        ///
        /// The gradient holds the partial derivative of every input, also of an exact input.
        ///
        /// # Errors
        ///
        #[doc = concat!("As [`", stringify!($u), "`], and [`UncertainError::InvalidCorrelation`] for a bad matrix.")]
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_network::quality::", stringify!($prop), ";")]
        /// // Test numbers.
        #[doc = concat!("let r = ", stringify!($prop), "([", $(concat!($ex, "_f64, "),)+ "], [0.0; ", stringify!($n), "], None).unwrap();")]
        /// assert!(r.std_dev == 0.0);
        /// ```
        ///
        /// # How it fits
        ///
        #[doc = concat!("It is the lower-level form of [`", stringify!($u), "`].")]
        pub fn $prop<T: Float>(
            x: [T; $n],
            std_dev: [T; $n],
            corr: Option<&[[T; $n]; $n]>,
        ) -> Result<Propagated<T, $n>, UncertainError> {
            $core(x, std_dev, corr, true)
        }
    };
}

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

u_forms!(
    bulk_decay,
    bulk_decay_u,
    bulk_decay_propagate,
    core_bulk_decay,
    3,
    [c0, k, time],
    "Gives the concentration after bulk decay for measured inputs, with its standard deviation.",
    "A concentration or time near 0 gives the warning `near_limit`.",
    ("2.0", "0.001", "600.0")
);
u_forms!(
    wall_rate_first_order,
    wall_rate_first_order_u,
    wall_rate_first_order_propagate,
    core_wall_rate_first_order,
    3,
    [kw, kf, radius],
    "Gives the first-order wall rate for measured inputs, with its standard deviation.",
    "An input near its lower limit gives the warning `near_limit`.",
    ("0.0001", "0.0002", "0.05")
);
u_forms!(
    pipe_travel_time,
    pipe_travel_time_u,
    pipe_travel_time_propagate,
    core_pipe_travel_time,
    3,
    [length, diameter, flow],
    "Gives the travel time in a pipe for measured inputs, with its standard deviation.",
    "An input near its lower limit gives the warning `near_limit`.",
    ("1000.0", "0.3", "0.05")
);
u_forms!(
    pipe_step_outlet_lag,
    pipe_step_outlet_lag_u,
    pipe_step_outlet_lag_propagate,
    core_pipe_step_outlet_lag,
    5,
    [c_old, c_new, k, travel_time, time],
    "Gives the outlet concentration of a pipe step for measured inputs, with its standard deviation.",
    "Within 2 standard deviations of `time = travel_time` the formula jumps unless `c_old` and `c_new` agree: a small step gives the warning `near_limit`, a large step gives an error.",
    ("2.0", "1.0", "0.00001", "100.0", "50.0")
);
u_forms!(
    tank_cmix_step,
    tank_cmix_step_u,
    tank_cmix_step_propagate,
    core_tank_cmix_step,
    6,
    [volume, conc, c_in, inflow, outflow, dt],
    "Gives the concentration of a mixed tank after one step for measured inputs, with its standard deviation.",
    "Near equal inflow and outflow the branch of the formula changes with no step in the value: the result has the warning `near_limit`.",
    ("100.0", "1.0", "2.0", "0.5", "0.3", "60.0")
);
