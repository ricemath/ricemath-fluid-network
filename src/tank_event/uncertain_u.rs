//! Independent uncertainty for measured records and scalar event times.

use super::{event_step, tank_event_time_lin};
use crate::uncertain::UncertainError;
use crate::{Float, Tank};
use num_core::measured::{Measured, Uncertain};

/// Independent first-order uncertainty of [`tank_event_time_lin`].
///
/// # Usage
/// Every real tank field, current level, target and inflow can be measured. `None`
/// preserves the plain absence of a future event; no uncertainty is assigned to it.
///
/// # Errors
/// The original nominal error, or `UncertainError::NoOutput` for an unavailable slope.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{Measured, Tank, tank_event::tank_event_time_lin_u};
/// let tank = Tank { elevation: Measured::exact(0.0_f64), init_level: Measured::exact(1.0),
///     min_level: Measured::exact(0.0), max_level: Measured::exact(4.0), diameter: Measured::exact(2.0) };
/// let r = tank_event_time_lin_u(&tank, Measured::new(1.0, 0.01).unwrap(), Measured::exact(3.0), Measured::exact(0.02)).unwrap().unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
/// [`tank_event_time_lin`], [`event_step_u`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank_event.md#tank_event_time_lin_u`
pub fn tank_event_time_lin_u<T: Float>(
    tank: &Tank<Measured<T>>,
    level: Measured<T>,
    target: Measured<T>,
    inflow: Measured<T>,
) -> Result<Option<Uncertain<T>>, UncertainError> {
    use crate::tank::{measured_tank, tank_fields};
    let [elevation, init_level, min_level, max_level, diameter] = measured_tank(tank);
    let plain = tank_fields(measured_tank(tank).map(|m| m.value()));
    let Some(nominal) = tank_event_time_lin(&plain, level.value(), target.value(), inflow.value())?
    else {
        return Ok(None);
    };
    let [out] = crate::numeric_slope::evaluate(
        [nominal],
        [
            elevation, init_level, min_level, max_level, diameter, level, target, inflow,
        ],
        [
            "elevation",
            "init_level",
            "min_level",
            "max_level",
            "diameter",
            "level",
            "target",
            "inflow",
        ],
        |&[
            elevation,
            init_level,
            min_level,
            max_level,
            diameter,
            level,
            target,
            inflow,
        ]: &[f64; 8]| {
            let t = tank_fields([elevation, init_level, min_level, max_level, diameter]);
            tank_event_time_lin(&t, level, target, inflow)
                .ok()
                .flatten()
                .map(|v| [v])
        },
    )?;
    Ok(Some(out))
}

/// Independent first-order uncertainty of [`event_step`].
///
/// # Usage
/// Measures both candidate times. With no event, only the time step is measured.
/// An uncertain tie is a corner and has no single slope.
///
/// # Errors
/// The original nominal error, or `UncertainError::NoOutput` for an unavailable slope.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{Measured, tank_event::event_step_u};
/// let r = event_step_u(Measured::exact(10.0_f64), Some(Measured::new(3.0, 0.01).unwrap())).unwrap();
/// assert!((r.std_dev - 0.01).abs() < 1e-10);
/// ```
///
/// # See also
/// [`event_step`], [`tank_event_time_lin_u`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank_event.md#event_step_u`
pub fn event_step_u<T: Float>(
    dt: Measured<T>,
    event: Option<Measured<T>>,
) -> Result<Uncertain<T>, UncertainError> {
    let nominal = event_step(dt.value(), event.map(|m| m.value()))?;
    let [out] = crate::numeric_slope::evaluate(
        [nominal],
        [dt, event.unwrap_or(Measured::exact(T::ZERO))],
        ["dt", "event"],
        |&[dt, time]: &[f64; 2]| event_step(dt, event.map(|_| time)).ok().map(|v| [v]),
    )?;
    Ok(out)
}
