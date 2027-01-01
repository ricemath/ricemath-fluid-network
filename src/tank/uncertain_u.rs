//! Independent uncertainty for measured records and scalar event times.

use super::{measured_tank, tank_fields, tank_fill_time, tank_step, tank_volume};
use crate::uncertain::UncertainError;
use crate::{Float, Tank};
use num_core::measured::{Measured, Uncertain};

/// Independent first-order uncertainty of [`tank_volume`].
///
/// # Usage
/// Supply one measured number for every tank field and real argument. Exact fields use
/// `Measured::exact`. Standard deviations are computed in f64 and rounded once.
///
/// # Errors
/// The original nominal error, or `UncertainError::NoOutput` when slopes do not agree
/// or a standard deviation is not finite. Near domain limits a warning is returned.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{Measured, Tank, tank::tank_volume_u};
/// let tank = Tank { elevation: Measured::exact(0.0_f64), init_level: Measured::exact(1.0),
///     min_level: Measured::exact(0.0), max_level: Measured::exact(4.0), diameter: Measured::exact(2.0) };
/// let r = tank_volume_u(&tank, Measured::new(2.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
/// [`tank_volume`]: the plain call, whose result bits are retained.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank.md#tank_volume_u`
pub fn tank_volume_u<T: Float>(
    tank: &Tank<Measured<T>>,
    level: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let [elevation, init_level, min_level, max_level, diameter] = measured_tank(tank);
    let plain = tank_fields(measured_tank(tank).map(|m| m.value()));
    let nominal = tank_volume(&plain, level.value())?;
    let [out] = crate::numeric_slope::evaluate(
        [nominal],
        [elevation, init_level, min_level, max_level, diameter, level],
        [
            "elevation",
            "init_level",
            "min_level",
            "max_level",
            "diameter",
            "level",
        ],
        |&[elevation, init_level, min_level, max_level, diameter, level]: &[f64; 6]| {
            let t = tank_fields([elevation, init_level, min_level, max_level, diameter]);
            tank_volume(&t, level).ok().map(|v| [v])
        },
    )?;
    Ok(out)
}

/// Independent first-order uncertainty of [`tank_step`].
///
/// # Usage
/// Supply one measured number for every tank field and real argument. Exact fields use
/// `Measured::exact`. Standard deviations are computed in f64 and rounded once.
///
/// # Errors
/// The original nominal error, or `UncertainError::NoOutput` when slopes do not agree
/// or a standard deviation is not finite. Near domain limits a warning is returned.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{Measured, Tank, tank::tank_step_u};
/// let tank = Tank { elevation: Measured::exact(0.0_f64), init_level: Measured::exact(1.0),
///     min_level: Measured::exact(0.0), max_level: Measured::exact(4.0), diameter: Measured::exact(2.0) };
/// let r = tank_step_u(&tank, Measured::new(1.0, 0.01).unwrap(), Measured::exact(0.02), Measured::exact(10.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
/// [`tank_step`]: the plain call, whose result bits are retained.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank.md#tank_step_u`
pub fn tank_step_u<T: Float>(
    tank: &Tank<Measured<T>>,
    level: Measured<T>,
    inflow: Measured<T>,
    dt: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let [elevation, init_level, min_level, max_level, diameter] = measured_tank(tank);
    let plain = tank_fields(measured_tank(tank).map(|m| m.value()));
    let nominal = tank_step(&plain, level.value(), inflow.value(), dt.value())?;
    let [out] = crate::numeric_slope::evaluate(
        [nominal],
        [
            elevation, init_level, min_level, max_level, diameter, level, inflow, dt,
        ],
        [
            "elevation",
            "init_level",
            "min_level",
            "max_level",
            "diameter",
            "level",
            "inflow",
            "dt",
        ],
        |&[
            elevation,
            init_level,
            min_level,
            max_level,
            diameter,
            level,
            inflow,
            dt,
        ]: &[f64; 8]| {
            let t = tank_fields([elevation, init_level, min_level, max_level, diameter]);
            tank_step(&t, level, inflow, dt).ok().map(|v| [v])
        },
    )?;
    Ok(out)
}

/// Independent first-order uncertainty of [`tank_fill_time`].
///
/// # Usage
/// Supply one measured number for every tank field and real argument. Exact fields use
/// `Measured::exact`. Standard deviations are computed in f64 and rounded once.
///
/// # Errors
/// The original nominal error, or `UncertainError::NoOutput` when slopes do not agree
/// or a standard deviation is not finite. Near domain limits a warning is returned.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{Measured, Tank, tank::tank_fill_time_u};
/// let tank = Tank { elevation: Measured::exact(0.0_f64), init_level: Measured::exact(1.0),
///     min_level: Measured::exact(0.0), max_level: Measured::exact(4.0), diameter: Measured::exact(2.0) };
/// let r = tank_fill_time_u(&tank, Measured::new(1.0, 0.01).unwrap(), Measured::exact(0.02)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
/// [`tank_fill_time`]: the plain call, whose result bits are retained.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank.md#tank_fill_time_u`
pub fn tank_fill_time_u<T: Float>(
    tank: &Tank<Measured<T>>,
    level: Measured<T>,
    inflow: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let [elevation, init_level, min_level, max_level, diameter] = measured_tank(tank);
    let plain = tank_fields(measured_tank(tank).map(|m| m.value()));
    let nominal = tank_fill_time(&plain, level.value(), inflow.value())?;
    let [out] = crate::numeric_slope::evaluate(
        [nominal],
        [
            elevation, init_level, min_level, max_level, diameter, level, inflow,
        ],
        [
            "elevation",
            "init_level",
            "min_level",
            "max_level",
            "diameter",
            "level",
            "inflow",
        ],
        |&[
            elevation,
            init_level,
            min_level,
            max_level,
            diameter,
            level,
            inflow,
        ]: &[f64; 7]| {
            let t = tank_fields([elevation, init_level, min_level, max_level, diameter]);
            tank_fill_time(&t, level, inflow).ok().map(|v| [v])
        },
    )?;
    Ok(out)
}

/// Horizontal tank area with independent first-order uncertainty in diameter.
///
/// # Usage
/// All tank fields are measured and nominally validated; only diameter affects area.
/// Precision: the analytic slope is evaluated in f64 and rounded once to the output type.
///
/// # Errors
/// The nominal tank error, or an unavailable non-finite standard deviation.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{Measured, Tank, tank::tank_area_u};
/// let tank = Tank { elevation: Measured::exact(0.0_f64), init_level: Measured::exact(1.0),
///     min_level: Measured::exact(0.0), max_level: Measured::exact(4.0),
///     diameter: Measured::new(2.0, 0.01).unwrap() };
/// assert!(tank_area_u(&tank).unwrap().std_dev > 0.0);
/// ```
///
/// # See also
/// [`super::tank_area`]: the plain value, retained bit for bit.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank.md#tank_area_u`
pub fn tank_area_u<T: Float>(tank: &Tank<Measured<T>>) -> Result<Uncertain<T>, UncertainError> {
    let plain = tank_fields(measured_tank(tank).map(|m| m.value()));
    let value = super::tank_area(&plain)?;
    let diameter = tank.diameter.value().to_f64();
    let sd = tank.diameter.std_dev().to_f64();
    let std_dev = T::from_f64(core::f64::consts::PI / 2.0 * diameter * sd);
    if !std_dev.is_finite() {
        return Err(UncertainError::NoOutput {
            reason: "the standard deviation is not finite",
        });
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning: (sd > 0.0 && diameter - 2.0 * sd <= 0.0).then_some(num_core::measured::Warning {
            kind: num_core::measured::WarningKind::NearLimit,
            input: "diameter",
        }),
    })
}
