//! Tank events inside a hydraulic step: the time at which a tank reaches a target level
//! (full, empty or a control level) at a constant net inflow, and the shortened step.
//! Method: LIN, the linear time from the volume gap, `t = (V(target) - V(level)) / inflow`.
//! Source: the tank mass balance `dV/dt = inflow`; no source text was read. A root-finding
//! method on the integrated level gives the same time for a cylinder or a piecewise-linear
//! volume curve, so it is left out.

use crate::error::{Error, check_finite, check_non_negative, check_positive, values};
use crate::float::Float;
use crate::model::Tank;
use crate::tank::{curve_tank_volume, tank_volume};

/// Time from a volume gap and a net inflow; `None` when no event is ahead.
fn event_time<T: Float>(gap: T, inflow: T) -> Result<Option<T>, Error> {
    check_finite("inflow", inflow)?;
    if inflow == T::ZERO || gap * inflow < T::ZERO {
        return Ok(None);
    }
    let [time] = values([gap / inflow])?;
    Ok(Some(time))
}

/// Gives the time that a round tank needs to reach a level that you choose, when the net inflow
/// stays constant.
///
/// Time in s to reach `target` level (m) in a cylindrical tank at constant net inflow (m^3/s).
///
/// # Usage
/// `level` and `target` lie in `[min_level, max_level]`. Returns `None` for zero inflow or
/// a flow away from the target. A target equal to the level gives `Some(0)`.
///
/// # Errors
/// [`Error::InvalidInput`] for an invalid tank, level, target or nonfinite inflow;
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{Tank, tank_event::tank_event_time_lin};
/// let tank = Tank { elevation: 0.0, init_level: 1.0, min_level: 0.0,
///                   max_level: 4.0, diameter: 2.0 };
/// assert!(tank_event_time_lin(&tank, 1.0, 4.0, 0.02).unwrap().is_some());
/// assert_eq!(tank_event_time_lin(&tank, 1.0, 4.0, -0.02), Ok(None));
/// ```
///
/// # How it fits
/// [`event_step`] cuts a time step at this time.
/// [`tank_fill_time`](crate::tank::tank_fill_time) is the time to a full or empty tank.
/// # See also
/// [`curve_tank_event_time_lin`], [`event_step`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank_event.md#tank_event_time_lin`
pub fn tank_event_time_lin<T: Float>(
    tank: &Tank<T>,
    level: T,
    target: T,
    inflow: T,
) -> Result<Option<T>, Error> {
    let now = tank_volume(tank, level)?;
    let end = tank_volume(tank, target)?;
    event_time(end - now, inflow)
}

/// Gives the time that a tank with a level and volume table needs to reach a level that you
/// choose, when the net inflow stays constant.
///
/// Time in s to reach `target` level (m) in a tank with a `(level, volume)` curve.
///
/// # Usage
/// Curve rules of [`curve_tank_volume`]; `level` and `target` lie within the curve.
/// Returns `None` for zero inflow or a flow away from the target.
///
/// # Errors
/// [`Error::InvalidInput`] for an invalid curve, level, target or nonfinite inflow;
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::tank_event::curve_tank_event_time_lin;
/// let curve = [[0.0, 0.0], [4.0, 8.0]];
/// assert_eq!(curve_tank_event_time_lin(&curve, 1.0, 4.0, 2.0), Ok(Some(3.0)));
/// ```
///
/// # How it fits
/// [`tank_event_time_lin`] is for a round tank. [`event_step`] cuts a time step at this time.
/// # See also
/// [`tank_event_time_lin`], [`event_step`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank_event.md#curve_tank_event_time_lin`
pub fn curve_tank_event_time_lin<T: Float>(
    curve: &[[T; 2]],
    level: T,
    target: T,
    inflow: T,
) -> Result<Option<T>, Error> {
    let now = curve_tank_volume(curve, level)?;
    let end = curve_tank_volume(curve, target)?;
    event_time(end - now, inflow)
}

/// Gives the length of a time step. It cuts the step short when an event, such as a tank that
/// gets full, comes first.
///
/// The step length in s, cut to the event time when the event comes first.
///
/// # Usage
/// `dt` is finite and positive; `event` is a result of an event-time function. `None`
/// leaves `dt` unchanged.
///
/// # Errors
/// [`Error::InvalidInput`] for `dt` not finite and positive.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::tank_event::event_step;
/// assert_eq!(event_step(10.0, Some(3.0)), Ok(3.0));
/// assert_eq!(event_step(10.0, None), Ok(10.0));
/// ```
///
/// # How it fits
/// The event time comes from [`tank_event_time_lin`] or [`curve_tank_event_time_lin`].
/// [`tank_step`](crate::tank::tank_step) can use the step.
/// # See also
/// [`tank_event_time_lin`], [`curve_tank_event_time_lin`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank_event.md#event_step`
pub fn event_step<T: Float>(dt: T, event: Option<T>) -> Result<T, Error> {
    check_positive("dt", dt)?;
    if let Some(time) = event {
        check_non_negative("event", time)?;
    }
    Ok(match event {
        Some(time) if time < dt => time,
        _ => dt,
    })
}

use crate::uncertain::UncertainError;

mod uncertain_u;
pub use uncertain_u::*;

#[rustfmt::skip]
#[path = "generated/tank_event.rs"]
mod forms;
pub use forms::*;
