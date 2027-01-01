//! Water quality of a pipe network: first-order bulk and wall reactions, mixing at a node,
//! plug-flow (Lagrangian) transport in a pipe, and tank mixing (CMIX, FIFO, LIFO).
//! Units: concentration in any one unit (mg/L), time in s, rate in 1/s, volume in m^3,
//! flow in m^3/s, length in m.
//! Source: EPANET 2 Users Manual (Rossman 2000), public domain; no solver code was read.

use crate::error::{Error, check_finite, check_non_negative, check_positive, invalid, values};
use crate::float::Float;

/// Gives the concentration of a substance, such as chlorine, after some time in the water, when
/// the substance breaks down at a steady rate.
///
/// First-order reaction: concentration in mg/L after `time` s from `c0` at rate `k` (1/s).
///
/// # Usage
/// `c = c0 * exp(-k * time)`. `k > 0` is decay, `k < 0` is growth. `c0` and `time` are
/// finite and not negative; `k` is finite.
///
/// # Errors
/// [`Error::InvalidInput`] for a bad argument; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::quality::bulk_decay;
/// let c = bulk_decay(1.0_f64, core::f64::consts::LN_2 / 10.0, 10.0).unwrap();
/// assert!((c - 0.5).abs() < 1e-12);
/// ```
/// # How it fits
/// [`wall_rate_first_order`] gives a rate for the reaction at the pipe wall.
/// [`pipe_step_outlet_lag`] uses a rate like this one. Method: the [Exponential
/// decay](https://en.wikipedia.org/wiki/Exponential_decay).
/// # See also
/// [`wall_rate_first_order`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/quality.md#bulk_decay`
pub fn bulk_decay<T: Float>(c0: T, k: T, time: T) -> Result<T, Error> {
    check_non_negative("c0", c0)?;
    check_finite("k", k)?;
    check_non_negative("time", time)?;
    let [c] = values([c0 * (-(k * time)).exp()])?;
    Ok(c)
}

/// Gives one rate for the reaction of a substance at the pipe wall. The rate joins the speed of
/// the reaction and the speed at which the substance reaches the wall.
///
/// Effective first-order wall reaction rate in 1/s, with mass transfer to the wall.
///
/// # Usage
/// `k = 2 kw kf / (r (kw + kf))`, `kw` the wall rate constant (m/s), `kf` the mass transfer
/// coefficient (m/s), `r` the pipe radius (m). `kw` is finite and not negative; `kf` and `r`
/// are finite and positive.
///
/// # Errors
/// [`Error::InvalidInput`] for a bad argument; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::quality::wall_rate_first_order;
/// // kw = kf gives k = kf / r.
/// assert!((wall_rate_first_order(1e-6_f64, 1e-6, 0.1).unwrap() - 1e-5).abs() < 1e-17);
/// ```
/// # How it fits
/// Use the rate as `k` in [`bulk_decay`] or [`pipe_step_outlet_lag`].
/// # See also
/// [`bulk_decay`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/quality.md#wall_rate_first_order`
pub fn wall_rate_first_order<T: Float>(kw: T, kf: T, radius: T) -> Result<T, Error> {
    check_non_negative("kw", kw)?;
    check_positive("kf", kf)?;
    check_positive("radius", radius)?;
    let two = T::ONE + T::ONE;
    let [k] = values([two * kw * kf / (radius * (kw + kf))])?;
    Ok(k)
}

/// Gives the concentration after several streams join at a node. It is the average of the
/// concentrations, weighted by the flows.
///
/// Concentration at a node that mixes inflows: the flow-weighted mean.
///
/// # Usage
/// `flows` in m^3/s, finite and not negative; `concs` in mg/L, same length, finite and not
/// negative. The total inflow is positive.
///
/// # Errors
/// [`Error::InvalidInput`] for slices of different or zero length, a bad value or a zero
/// total inflow.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::quality::node_mix;
/// assert_eq!(node_mix(&[1.0_f64, 3.0], &[10.0, 20.0]), Ok(17.5));
/// assert!(node_mix(&[0.0_f64], &[10.0]).is_err());
/// ```
/// # How it fits
/// [`tank_cmix_step`] does the same for a tank over a period of time.
/// # See also
/// [`tank_cmix_step`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/quality.md#node_mix`
pub fn node_mix<T: Float>(flows: &[T], concs: &[T]) -> Result<T, Error> {
    if flows.len() != concs.len() || flows.is_empty() {
        return Err(invalid("flows", "length differs from concs or is zero"));
    }
    let mut total = T::ZERO;
    let mut mass = T::ZERO;
    for (&q, &c) in flows.iter().zip(concs) {
        check_non_negative("flow", q)?;
        check_non_negative("conc", c)?;
        total = total + q;
        mass = mass + q * c;
    }
    check_positive("total inflow", total)?;
    let [c] = values([mass / total])?;
    Ok(c)
}

/// Gives the concentration at the outlet of a pipe after the concentration at the inlet makes a
/// step. The water moves along the pipe as a plug.
///
/// Plug-flow (Lagrangian, LAG) outlet concentration of a pipe after a step change at the inlet.
///
/// # Usage
/// The pipe holds `c_old` at time 0 and the inlet changes to `c_new` at time 0. Water
/// travels the pipe in `travel_time` s. Before the front arrives (`time < travel_time`) the
/// outlet holds `c_old`, reacting at `k` (1/s) for `time`; from `travel_time` on it is
/// `c_new` reacted for `travel_time`. All times and concentrations are finite and not
/// negative; `travel_time` is positive.
///
/// # Errors
/// [`Error::InvalidInput`] for a bad argument; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::quality::pipe_step_outlet_lag;
/// assert_eq!(pipe_step_outlet_lag(0.0_f64, 1.0, 0.0, 100.0, 100.0), Ok(1.0));
/// assert_eq!(pipe_step_outlet_lag(0.0_f64, 1.0, 0.0, 100.0, 99.0), Ok(0.0));
/// ```
/// # How it fits
/// Find the travel time with [`pipe_travel_time`]. [`node_mix`] joins the outlets of several
/// pipes at a node.
/// # See also
/// [`pipe_travel_time`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/quality.md#pipe_step_outlet_lag`
pub fn pipe_step_outlet_lag<T: Float>(
    c_old: T,
    c_new: T,
    k: T,
    travel_time: T,
    time: T,
) -> Result<T, Error> {
    check_positive("travel_time", travel_time)?;
    check_non_negative("time", time)?;
    check_non_negative("c_old", c_old)?;
    check_non_negative("c_new", c_new)?;
    if time < travel_time {
        bulk_decay(c_old, k, time)
    } else {
        bulk_decay(c_new, k, travel_time)
    }
}

/// Gives the time that the water needs to go through a pipe, from its length, its diameter and
/// its flow.
///
/// Travel time in s through a pipe: `length * area / flow`.
///
/// # Usage
/// `length` in m, `diameter` in m, `flow` in m^3/s; all finite and positive.
///
/// # Errors
/// [`Error::InvalidInput`] for a bad argument; [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::quality::pipe_travel_time;
/// let t = pipe_travel_time(100.0_f64, 2.0, 1.0).unwrap();
/// assert!((t - 100.0 * core::f64::consts::PI).abs() < 1e-9);
/// ```
/// # How it fits
/// Use the time in [`pipe_step_outlet_lag`].
/// # See also
/// [`pipe_step_outlet_lag`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/quality.md#pipe_travel_time`
pub fn pipe_travel_time<T: Float>(length: T, diameter: T, flow: T) -> Result<T, Error> {
    check_positive("length", length)?;
    check_positive("diameter", diameter)?;
    check_positive("flow", flow)?;
    let quarter_pi = T::from_f64(core::f64::consts::FRAC_PI_4);
    let [t] = values([length * quarter_pi * diameter * diameter / flow])?;
    Ok(t)
}

/// Gives the concentration in a tank after some time, when the water in the tank is always
/// fully mixed.
///
/// Complete-mix (CMIX) tank concentration in mg/L after `dt` s at constant flows (exact).
///
/// # Usage
/// The tank holds `volume` m^3 at `conc`; `inflow` and `outflow` in m^3/s (not negative,
/// constant over `dt`) with inflow concentration `c_in`. The volume at the end,
/// `volume + (inflow - outflow) dt`, is positive. The outflow concentration is the tank
/// concentration. Without reaction.
///
/// # Errors
/// [`Error::InvalidInput`] for a bad argument or an end volume not positive.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::quality::tank_cmix_step;
/// // Constant volume: C = Cin + (C0 - Cin) exp(-Q dt / V).
/// let c = tank_cmix_step(100.0_f64, 0.0, 1.0, 1.0, 1.0, 100.0).unwrap();
/// assert!((c - (1.0 - (-1.0_f64).exp())).abs() < 1e-12);
/// ```
/// # How it fits
/// [`tank_fifo_outflow`] and [`tank_lifo_outflow`] are for tanks where the water does not mix.
/// [`node_mix`] joins streams at a node.
/// # See also
/// [`tank_fifo_outflow`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/quality.md#tank_cmix_step`
pub fn tank_cmix_step<T: Float>(
    volume: T,
    conc: T,
    c_in: T,
    inflow: T,
    outflow: T,
    dt: T,
) -> Result<T, Error> {
    check_positive("volume", volume)?;
    check_non_negative("conc", conc)?;
    check_non_negative("c_in", c_in)?;
    check_non_negative("inflow", inflow)?;
    check_non_negative("outflow", outflow)?;
    check_non_negative("dt", dt)?;
    let net = inflow - outflow;
    let end = volume + net * dt;
    check_positive("end volume", end)?;
    // ratio = (V/end)^(Q/net) = exp(-(Q dt / V) ln(1 + x) / x), x = net dt / V: no division by net.
    let x = net * dt / volume;
    let shape = if x == T::ZERO { T::ONE } else { x.ln_1p() / x };
    let ratio = (-(inflow * dt / volume) * shape).exp();
    let [c] = values([c_in + (conc - c_in) * ratio])?;
    Ok(c)
}

/// Mean concentration of `take` m^3 drawn from segments in the given order.
fn draw<'a, T: Float + 'a>(
    segs: impl Iterator<Item = (&'a T, &'a T)>,
    take: T,
) -> Result<T, Error> {
    check_positive("outflow volume", take)?;
    let mut left = take;
    let mut mass = T::ZERO;
    for (&v, &c) in segs {
        check_non_negative("segment volume", v)?;
        check_non_negative("segment conc", c)?;
        let part = if v < left { v } else { left };
        mass = mass + part * c;
        left = left - part;
        if left <= T::ZERO {
            let [c] = values([mass / take])?;
            return Ok(c);
        }
    }
    Err(invalid("outflow volume", "exceeds the tank volume"))
}

/// Gives the concentration of the water that leaves a tank when the oldest water leaves first
/// (first in, first out).
///
/// First-in first-out (FIFO) tank outflow concentration in mg/L for `out_volume` m^3.
///
/// # Usage
/// `volumes` (m^3) and `concs` (mg/L) are segments from oldest to newest, same length. The
/// outflow draws the oldest water first. `out_volume` is positive and not more than the
/// total volume.
///
/// # Errors
/// [`Error::InvalidInput`] for a bad argument, slices of different length or an outflow
/// above the tank volume.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::quality::tank_fifo_outflow;
/// assert_eq!(tank_fifo_outflow(&[1.0_f64, 1.0], &[2.0, 4.0], 1.5), Ok(8.0 / 3.0));
/// ```
/// # How it fits
/// [`tank_lifo_outflow`] takes the newest water first. [`tank_cmix_step`] is for a tank that is
/// fully mixed.
/// # See also
/// [`tank_lifo_outflow`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/quality.md#tank_fifo_outflow`
pub fn tank_fifo_outflow<T: Float>(volumes: &[T], concs: &[T], out_volume: T) -> Result<T, Error> {
    if volumes.len() != concs.len() {
        return Err(invalid("volumes", "length differs from concs"));
    }
    if volumes.iter().any(|v| !(v.is_finite() && *v >= T::ZERO))
        || concs.iter().any(|c| !(c.is_finite() && *c >= T::ZERO))
    {
        return Err(invalid(
            "volumes",
            "volumes and concs must be finite and not less than 0",
        ));
    }
    draw(volumes.iter().zip(concs), out_volume)
}

/// Gives the concentration of the water that leaves a tank when the newest water leaves first
/// (last in, first out).
///
/// Last-in first-out (LIFO) tank outflow concentration in mg/L for `out_volume` m^3.
///
/// # Usage
/// As [`tank_fifo_outflow`], but the outflow draws the newest water first.
///
/// # Errors
/// [`Error::InvalidInput`] for a bad argument, slices of different length or an outflow
/// above the tank volume.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::quality::tank_lifo_outflow;
/// assert_eq!(tank_lifo_outflow(&[1.0_f64, 1.0], &[2.0, 4.0], 1.5), Ok(10.0 / 3.0));
/// ```
/// # How it fits
/// [`tank_fifo_outflow`] takes the oldest water first. [`tank_cmix_step`] is for a tank that is
/// fully mixed.
/// # See also
/// [`tank_fifo_outflow`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/quality.md#tank_lifo_outflow`
pub fn tank_lifo_outflow<T: Float>(volumes: &[T], concs: &[T], out_volume: T) -> Result<T, Error> {
    if volumes.len() != concs.len() {
        return Err(invalid("volumes", "length differs from concs"));
    }
    if volumes.iter().any(|v| !(v.is_finite() && *v >= T::ZERO))
        || concs.iter().any(|c| !(c.is_finite() && *c >= T::ZERO))
    {
        return Err(invalid(
            "volumes",
            "volumes and concs must be finite and not less than 0",
        ));
    }
    draw(volumes.iter().rev().zip(concs.iter().rev()), out_volume)
}

mod uncertain_u;
pub use self::uncertain_u::*;

#[rustfmt::skip]
#[path = "generated/quality.rs"]
mod forms;
pub use forms::*;
