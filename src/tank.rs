//! Cylindrical tanks and demand patterns: the tank area and volume, one explicit time step
//! of the tank level, and the multiplier of a demand pattern at a time.
//!
//! Status: implemented. Row `TANKS-AND-PATTERNS` writes this module and its test file
//! `tests/tank.rs`, and sets `status: implemented` in `spec/tank.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes). The tank type is `crate::model::Tank`.
//! Levels in m, flows in m^3/s, times in s.
//!
//! ```text
//! pub fn tank_area<T: Float>(tank: &Tank<T>) -> Result<T, Error>
//! pub fn tank_volume<T: Float>(tank: &Tank<T>, level: T) -> Result<T, Error>
//! pub fn tank_step<T: Float>(tank: &Tank<T>, level: T, inflow: T, dt: T) -> Result<T, Error>
//! pub fn pattern_factor<T: Float>(factors: &[T], step: T, time: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/tank.yaml` | `tank_area`, `tank_volume`, `tank_step`, `pattern_factor` | `values.tsv tank_area`, `tank_volume`, `tank_step`, `pattern_factor` |
//!
//! Input rules (checked first, in this order): `tank.check()` (it names the field); `level`
//! finite and in `[min_level, max_level]` (`level`); `inflow` finite; `dt` finite and
//! greater than 0. `pattern_factor`: `factors` not empty, each finite and not less than 0
//! (`factors`); `step` finite and greater than 0; `time` finite and not less than 0. A
//! result that is not finite: `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, function `tank_step`; `a = crate::model::area(d)`):
//!
//! ```text
//! tank_area = a; tank_volume = a * level
//! tank_step: new = level + inflow * dt / a, then clamped to [min_level, max_level]
//! pattern_factor: i = floor(time / step); m = i - len * floor(i / len) (the period
//!   index, exact for i < 2^24 in f32 and 2^53 in f64); the factor whose index is m
//!   (walk the slice with a float counter: no `as` cast, no indexing)
//! ```

use crate::error::{Error, check_finite, check_non_negative, check_positive, invalid, values};
use crate::float::Float;
use crate::model::{Tank, area};

/// `level` finite and inside `[min_level, max_level]`.
fn check_level<T: Float>(tank: &Tank<T>, level: T) -> Result<(), Error> {
    if level.is_finite() && level >= tank.min_level && level <= tank.max_level {
        Ok(())
    } else {
        Err(invalid(
            "level",
            "must be finite and in [min_level, max_level]",
        ))
    }
}

/// `factors` not empty, each finite and not less than 0.
fn check_factors<T: Float>(factors: &[T]) -> Result<(), Error> {
    if factors.is_empty() {
        return Err(invalid(
            "factors",
            "must hold at least one value, each finite and not less than 0",
        ));
    }
    for &factor in factors {
        check_non_negative("factors", factor)?;
    }
    Ok(())
}

/// The value whose float index is `index`. `index` counts down by 1: no slice index.
///
/// A non-finite `index` selects nothing (`0`), and the caller reports [`Error::NoValue`].
fn factor_at<T: Float>(factors: &[T], index: T) -> T {
    let mut left = index;
    let mut chosen = T::ZERO;
    for &factor in factors {
        if left >= T::ZERO && left < T::ONE {
            chosen = factor;
        }
        left = left - T::ONE;
    }
    chosen
}

/// Clamp `new` to `[min_level, max_level]`. A NaN stays NaN (both comparisons are false).
pub(crate) fn clamp_level<T: Float>(new: T, min_level: T, max_level: T) -> T {
    if new < min_level {
        min_level
    } else if new > max_level {
        max_level
    } else {
        new
    }
}

/// Tells you the floor area of a round tank. You need it to turn a flow into a change of level.
///
/// The horizontal area of a cylindrical tank, `pi d^2 / 4` (m^2).
///
/// # Usage
///
/// Use for horizontal area in m^2; use [`tank_volume`] for stored water in m^3.
/// Supply a valid [`Tank`]: finite elevation and levels in m, with
/// `0 <= min_level <= init_level <= max_level`, and finite diameter in m greater than 0.
/// `d` is [`Tank::diameter`], not radius. All fields are checked by [`Tank::check`],
/// even though only the diameter enters the area.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a field rejected by [`Tank::check`];
/// [`Error::NoValue`] when the area is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::Tank;
/// use ricemath_fluid_network::tank_area;
/// // Test numbers: diameter 2 m, so the area is pi.
/// let tank = Tank::<f64> {
///     elevation: 0.0, init_level: 1.0, min_level: 0.0, max_level: 4.0, diameter: 2.0,
/// };
/// let area = tank_area(&tank).unwrap();
/// assert_eq!(area.to_bits(), core::f64::consts::PI.to_bits());
/// ```
///
/// # How it fits
///
/// [`tank_volume`] and [`tank_step`] use this area.
///
/// # See also
///
/// [`tank_volume`]: stored volume; [`tank_step`]: advance the water level.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank.md#tank_area`
pub fn tank_area<T: Float>(tank: &Tank<T>) -> Result<T, Error> {
    tank.check()?;
    let [a] = values([area(tank.diameter)])?;
    Ok(a)
}

/// Tells you how much water a round tank holds at a given level.
///
/// The water volume of a cylindrical tank, `A * level` (m^3), with `A = pi d^2 / 4`.
///
/// # Usage
///
/// Use for stored volume in m^3; use [`tank_area`] for horizontal area alone.
/// Supply a valid [`Tank`] as checked by [`Tank::check`]: finite elevation and levels
/// in m, `0 <= min_level <= init_level <= max_level`, and finite positive diameter in m.
/// `level` must be finite in m and in `[min_level, max_level]`.
/// Pass depth above the tank bottom, not elevation plus depth; minimum level is not
/// subtracted from the volume.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a field rejected by [`Tank::check`], or `level`
/// when non-finite or outside the level limits; [`Error::NoValue`] when the volume
/// is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::Tank;
/// use ricemath_fluid_network::tank_volume;
/// // Test numbers: diameter 2 m and level 2 m, so the volume is 2 pi.
/// let tank = Tank::<f64> {
///     elevation: 0.0, init_level: 1.0, min_level: 0.0, max_level: 4.0, diameter: 2.0,
/// };
/// let volume = tank_volume(&tank, 2.0).unwrap();
/// assert_eq!(volume.to_bits(), (2.0 * core::f64::consts::PI).to_bits());
/// ```
///
/// # How it fits
///
/// It uses [`tank_area`]. [`tank_step`] moves the level in time.
///
/// # See also
///
/// [`tank_area`]: horizontal area; [`tank_step`]: advance the water level.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank.md#tank_volume`
pub fn tank_volume<T: Float>(tank: &Tank<T>, level: T) -> Result<T, Error> {
    tank.check()?;
    check_level(tank, level)?;
    let [volume] = values([area(tank.diameter) * level])?;
    Ok(volume)
}

/// Tells you the new water level of a tank after some time at a given inflow. Use it to move a
/// tank forward in time.
///
/// One explicit step of the tank level: `level + inflow * dt / A`, then clamped to
/// `[min_level, max_level]`.
///
/// # Usage
///
/// Advance one level; use [`crate::eps_run`] to also solve the network at each step.
/// Supply a valid [`Tank`] as checked by [`Tank::check`]: finite elevation and levels
/// in m, `0 <= min_level <= init_level <= max_level`, and finite positive diameter in m.
/// `level` is finite in m within those limits; finite `inflow` is in m^3/s (positive
/// fills, negative drains); `dt` is finite in s and greater than 0. `A = pi d^2 / 4`.
/// Pass depth, not total head. A step beyond a limit is clamped; it does not locate
/// the time at which that limit was reached.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a field rejected by [`Tank::check`]; `level` when
/// non-finite or outside `[min_level, max_level]`; `inflow` when non-finite;
/// `dt` when non-finite or nonpositive; [`Error::NoValue`] when the level is
/// not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::Tank;
/// use ricemath_fluid_network::tank_step;
/// // Test numbers: diameter 2 m (area = pi), level 1 m, inflow = pi m^3/s, dt = 1 s.
/// // 1 + pi * 1 / pi = 2, inside [0, 4]. A large inflow stops at the top level.
/// let tank = Tank::<f64> {
///     elevation: 0.0, init_level: 1.0, min_level: 0.0, max_level: 4.0, diameter: 2.0,
/// };
/// let level = tank_step(&tank, 1.0, core::f64::consts::PI, 1.0).unwrap();
/// assert_eq!(level.to_bits(), 2.0_f64.to_bits());
/// let full = tank_step(&tank, 1.0, 100.0, 100.0).unwrap();
/// assert_eq!(full.to_bits(), 4.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`eps_run`](crate::eps::eps_run) calls it for every tank at each step, with the net flow of
/// the pipes of the tank. It uses [`tank_area`]. Method: the [Euler
/// method](https://en.wikipedia.org/wiki/Euler_method).
///
/// # See also
///
/// [`tank_volume`]: stored volume at a level; [`crate::eps_run`]: repeated network steps.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank.md#tank_step`
pub fn tank_step<T: Float>(tank: &Tank<T>, level: T, inflow: T, dt: T) -> Result<T, Error> {
    tank.check()?;
    check_level(tank, level)?;
    check_finite("inflow", inflow)?;
    check_positive("dt", dt)?;
    let new = level + inflow * dt / area(tank.diameter);
    let [clamped] = values([clamp_level(new, tank.min_level, tank.max_level)])?;
    Ok(clamped)
}

/// Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can
/// give a high value in the morning and a low value at night.
///
/// The demand multiplier at `time`: `factors[floor(time / step) mod len]`.
///
/// # Usage
///
/// Select a repeating, piecewise constant demand multiplier; use [`crate::eps_run`]
/// to apply it during a network simulation. `factors` is nonempty, dimensionless,
/// finite and nonnegative; `step` is finite and positive in s, `time` finite and >= 0 in s.
/// Do not mix hours and seconds. A boundary selects the next factor, starting at time 0.
/// The index `i = floor(time / step)` is reduced modulo the number of factors.
/// Integer indices are exact below 2^24 in `f32` and 2^53 in `f64`; use `f64` for
/// longer runs that need individual steps resolved.
///
/// # Errors
///
/// [`Error::InvalidInput`] `factors`, `step` or `time` for the rule above;
/// [`Error::NoValue`] when the index or the factor is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::pattern_factor;
/// // Test numbers: floor(25 / 10) = 2, and 2 mod 3 = 2, so the factor is 4.
/// // One period later (30 s) repeats it.
/// let factors = [1.0_f64, 2.0, 4.0];
/// let factor = pattern_factor(&factors, 10.0, 25.0).unwrap();
/// assert_eq!(factor.to_bits(), 4.0_f64.to_bits());
/// let again = pattern_factor(&factors, 10.0, 55.0).unwrap();
/// assert_eq!(again.to_bits(), factor.to_bits());
/// ```
///
/// # How it fits
///
/// Multiply the base demand of a junction by this factor. [`eps_run`](crate::eps::eps_run) does
/// this at each step before it calls [`gga_solve`](crate::gga::gga_solve).
///
/// # See also
///
/// [`crate::eps_run`]: apply a pattern; [`tank_step`]: advance a tank over a time interval.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank.md#pattern_factor`
pub fn pattern_factor<T: Float>(factors: &[T], step: T, time: T) -> Result<T, Error> {
    check_factors(factors)?;
    check_positive("step", step)?;
    check_non_negative("time", time)?;
    let i = (time / step).floor();
    let n = factors.iter().fold(T::ZERO, |n, _| n + T::ONE);
    let m = i - n * (i / n).floor();
    // `m` is in the pair so a non-finite index is `NoValue`, not the factor 0.
    let [_, factor] = values([m, factor_at(factors, m)])?;
    Ok(factor)
}

/// Validate the entire curve before checking the query or interpolating.
fn check_curve<T: Float>(curve: &[[T; 2]]) -> Result<(), Error> {
    if curve.len() < 2 {
        return Err(invalid("curve", "must contain at least two points"));
    }
    let mut previous: Option<[T; 2]> = None;
    for &[level, volume] in curve {
        check_non_negative("curve", level)?;
        check_non_negative("curve", volume)?;
        if let Some([h, v]) = previous {
            if level <= h || volume <= v {
                return Err(invalid("curve", "coordinates must strictly increase"));
            }
        }
        previous = Some([level, volume]);
    }
    Ok(())
}
/// Walk consecutive points in the selected coordinate order without indexing.
fn curve_value<T: Float>(curve: &[[T; 2]], x: T, name: &'static str) -> Result<T, Error> {
    check_curve(curve)?;
    check_finite(name, x)?;
    let mut previous: Option<[T; 2]> = None;
    for &[level, volume] in curve {
        let [next_x, next_y] = if name == "level" {
            [level, volume]
        } else {
            [volume, level]
        };
        if x < next_x {
            let Some([left_x, left_y]) = previous else {
                return Err(invalid(name, "must be within the curve"));
            };
            let [y] = values([left_y + (x - left_x) * ((next_y - left_y) / (next_x - left_x))])?;
            return Ok(y);
        }
        previous = Some([next_x, next_y]);
    }
    if let Some([_, last_y]) = previous.filter(|[last_x, _]| x <= *last_x) {
        return values([last_y]).map(|[y]| y);
    }
    Err(invalid(name, "must be within the curve"))
}
/// Gives the volume of water in a tank at a level, from a table of level and volume points that
/// you give.
///
/// Stored volume in m^3 at a level in m.
///
/// # Usage
/// At least two finite `(level, volume)` points, initially nonnegative and strictly
/// increasing in both coordinates. The finite level must lie within the curve.
///
/// # Errors
/// [`Error::InvalidInput`]: `curve` first, then `level`; [`Error::NoValue`]: nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::tank::curve_tank_volume;
/// let volume = curve_tank_volume(&[[1.0_f64, 2.0], [3.0, 8.0]], 2.0).unwrap();
/// assert_eq!(volume.to_bits(), 5.0_f64.to_bits());
/// ```
///
/// # How it fits
/// [`curve_tank_level`] does the reverse. [`tank_volume`] is for a round tank. Method: the
/// [Linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation).
/// # See also
/// [`curve_tank_level`], [`tank_volume`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank.md#curve_tank_volume`
pub fn curve_tank_volume<T: Float>(curve: &[[T; 2]], level: T) -> Result<T, Error> {
    curve_value(curve, level, "level")
}
/// Gives the water level of a tank at a volume, from a table of level and volume points that
/// you give.
///
/// Water level in m at a volume in m^3, interpolated from caller points.
///
/// # Usage
/// The same curve rules as [`curve_tank_volume`]; finite volume within the curve.
///
/// # Errors
/// [`Error::InvalidInput`]: `curve` first, then `volume`; [`Error::NoValue`]: nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::tank::curve_tank_level;
/// let level = curve_tank_level(&[[1.0_f64, 2.0], [3.0, 8.0]], 5.0).unwrap();
/// assert_eq!(level.to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # How it fits
/// [`curve_tank_volume`] does the reverse. [`curve_tank_step`] moves the level in time. Method:
/// the [Linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation).
/// # See also
/// [`curve_tank_volume`], [`tank_step`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank.md#curve_tank_level`
pub fn curve_tank_level<T: Float>(curve: &[[T; 2]], volume: T) -> Result<T, Error> {
    curve_value(curve, volume, "volume")
}
/// Gives the time that a round tank needs to get full, or to get empty, at a constant inflow.
///
/// Time in seconds to reach the level limit in the direction of constant inflow.
/// # Usage
/// Positive inflow fills to `max_level`; negative inflow empties to `min_level`.
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid tank, level or nonfinite inflow;
/// [`Error::NoValue`] for zero inflow or a nonfinite result.
/// # Examples
/// ```
/// use ricemath_fluid_network::{Tank, tank::tank_fill_time};
/// let tank = Tank { elevation: 0.0, init_level: 1.0, min_level: 0.0,
///                   max_level: 4.0, diameter: 2.0 };
/// assert!(tank_fill_time(&tank, 1.0, 0.02).unwrap() > 0.0);
/// ```
/// # How it fits
/// [`curve_tank_fill_time`] is for a tank with a level and volume table. [`tank_step`] moves
/// the level in time.
/// # See also
/// [`tank_step`], [`curve_tank_fill_time`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank.md#tank_fill_time`
pub fn tank_fill_time<T: Float>(tank: &Tank<T>, level: T, inflow: T) -> Result<T, Error> {
    tank.check()?;
    check_level(tank, level)?;
    check_finite("inflow", inflow)?;
    let end = if inflow > T::ZERO {
        tank.max_level
    } else {
        tank.min_level
    };
    let gap = (end - level).abs();
    let [time] = values([gap * area(tank.diameter) / inflow.abs()])?;
    Ok(time)
}

/// Gives the time that a tank with a level and volume table needs to get full, or to get empty,
/// at a constant inflow.
///
/// Time in seconds to reach the endpoint of a caller volume curve.
/// # Usage
/// Positive inflow fills to the last point; negative inflow empties to the first.
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid curve, level or nonfinite inflow;
/// [`Error::NoValue`] for zero inflow or a nonfinite result.
/// # Examples
/// ```
/// use ricemath_fluid_network::tank::curve_tank_fill_time;
/// assert_eq!(curve_tank_fill_time(&[[0.0, 0.0], [4.0, 8.0]], 1.0, 2.0), Ok(3.0));
/// ```
/// # How it fits
/// [`tank_fill_time`] is for a round tank. [`curve_tank_step`] moves the level in time.
/// # See also
/// [`curve_tank_volume`], [`curve_tank_step`], [`tank_fill_time`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank.md#curve_tank_fill_time`
pub fn curve_tank_fill_time<T: Float>(curve: &[[T; 2]], level: T, inflow: T) -> Result<T, Error> {
    let volume = curve_tank_volume(curve, level)?;
    check_finite("inflow", inflow)?;
    let (Some(&[_, v0]), Some(&[_, v1])) = (curve.first(), curve.last()) else {
        return Err(invalid("curve", "must contain at least two points"));
    };
    let end = if inflow > T::ZERO { v1 } else { v0 };
    let gap = (end - volume).abs();
    let [time] = values([gap / inflow.abs()])?;
    Ok(time)
}

/// Gives the new level of a tank with a level and volume table after some time at a given inflow.
///
/// One explicit volume balance step, clamped to the caller curve endpoints.
/// # Usage
/// Add `inflow * dt` to the stored volume and interpolate its resulting level.
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid curve or level, nonfinite inflow,
/// or `dt` not finite and positive; [`Error::NoValue`] for a nonfinite result.
/// # Examples
/// ```
/// use ricemath_fluid_network::tank::curve_tank_step;
/// assert_eq!(curve_tank_step(&[[0.0, 0.0], [4.0, 8.0]], 1.0, 2.0, 10.0), Ok(4.0));
/// ```
/// # How it fits
/// [`tank_step`] is the same step for a round tank. [`curve_tank_level`] and
/// [`curve_tank_volume`] change between level and volume.
/// # See also
/// [`curve_tank_level`], [`curve_tank_fill_time`], [`tank_step`].
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/tank.md#curve_tank_step`
pub fn curve_tank_step<T: Float>(curve: &[[T; 2]], level: T, inflow: T, dt: T) -> Result<T, Error> {
    let volume = curve_tank_volume(curve, level)?;
    check_finite("inflow", inflow)?;
    check_positive("dt", dt)?;
    let (Some(&[_, v0]), Some(&[_, v1])) = (curve.first(), curve.last()) else {
        return Err(invalid("curve", "must contain at least two points"));
    };
    let [new] = values([curve_tank_level(
        curve,
        clamp_level(volume + inflow * dt, v0, v1),
    )?])?;
    Ok(new)
}

use crate::uncertain::UncertainError;
use num_core::measured::{Measured, Uncertain};

/// The measured tank fields in their record order.
pub(crate) fn measured_tank<T: Float>(tank: &Tank<Measured<T>>) -> [Measured<T>; 5] {
    [
        tank.elevation,
        tank.init_level,
        tank.min_level,
        tank.max_level,
        tank.diameter,
    ]
}

/// Construct a tank from its real fields.
pub(crate) fn tank_fields<T>(
    [elevation, init_level, min_level, max_level, diameter]: [T; 5],
) -> Tank<T> {
    Tank {
        elevation,
        init_level,
        min_level,
        max_level,
        diameter,
    }
}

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

#[rustfmt::skip]
#[path = "generated/tank.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutation_tests {
    #[test]
    fn factor_index_equal_to_count_selects_nothing() {
        // Given two factors, when the index is exactly 2, then no factor is chosen (0);
        // the last factor needs an index below 2.
        assert_eq!(
            super::factor_at(&[5.0_f64, 7.0], 2.0).to_bits(),
            0.0_f64.to_bits()
        );
        assert_eq!(
            super::factor_at(&[5.0_f64, 7.0], 1.0).to_bits(),
            7.0_f64.to_bits()
        );
        assert_eq!(
            super::factor_at(&[5.0_f64, 7.0], 0.5).to_bits(),
            5.0_f64.to_bits()
        );
    }

    #[test]
    fn clamp_preserves_signed_zero_at_equal_limits() {
        // Given equal signed-zero limits, when clamping zero, then retain the input bits.
        assert_eq!(
            super::clamp_level(-0.0_f64, 0.0, 1.0).to_bits(),
            (-0.0_f64).to_bits()
        );
        assert_eq!(
            super::clamp_level(0.0_f64, -1.0, -0.0).to_bits(),
            0.0_f64.to_bits()
        );
    }
}
