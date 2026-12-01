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

/// The length of `factors` as a float. A counter, not a cast.
fn len_as_float<T: Float>(factors: &[T]) -> T {
    factors.iter().fold(T::ZERO, |n, _| n + T::ONE)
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
fn clamp_level<T: Float>(new: T, min_level: T, max_level: T) -> T {
    if new < min_level {
        min_level
    } else if new > max_level {
        max_level
    } else {
        new
    }
}

/// The horizontal area of a cylindrical tank, `pi d^2 / 4` (m^2).
///
/// `d` is [`Tank::diameter`]. Checked first: [`Tank::check`].
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first bad field of `tank`;
/// [`Error::NoValue`] when the area is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::model::Tank;
/// use ricemath_fluid_network::tank::tank_area;
/// // Test numbers: diameter 2 m, so the area is pi.
/// let tank: Tank<f64> = Tank {
///     elevation: 0.0,
///     init_level: 1.0,
///     min_level: 0.0,
///     max_level: 4.0,
///     diameter: 2.0,
/// };
/// let area = tank_area(&tank).unwrap();
/// assert_eq!(area.to_bits(), core::f64::consts::PI.to_bits());
/// ```
pub fn tank_area<T: Float>(tank: &Tank<T>) -> Result<T, Error> {
    tank.check()?;
    let [a] = values([area(tank.diameter)])?;
    Ok(a)
}

/// The water volume of a cylindrical tank, `A * level` (m^3), with `A = pi d^2 / 4`.
///
/// Checked first, in order: [`Tank::check`], then `level` finite and in
/// `[min_level, max_level]`.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first bad field of `tank`, or `level`
/// when it is not finite and inside the level limits; [`Error::NoValue`] when the volume
/// is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::model::Tank;
/// use ricemath_fluid_network::tank::tank_volume;
/// // Test numbers: diameter 2 m and level 2 m, so the volume is 2 pi.
/// let tank: Tank<f64> = Tank {
///     elevation: 0.0,
///     init_level: 1.0,
///     min_level: 0.0,
///     max_level: 4.0,
///     diameter: 2.0,
/// };
/// let volume = tank_volume(&tank, 2.0).unwrap();
/// assert_eq!(volume.to_bits(), (2.0 * core::f64::consts::PI).to_bits());
/// ```
pub fn tank_volume<T: Float>(tank: &Tank<T>, level: T) -> Result<T, Error> {
    tank.check()?;
    check_level(tank, level)?;
    let [volume] = values([area(tank.diameter) * level])?;
    Ok(volume)
}

/// One explicit step of the tank level: `level + inflow * dt / A`, then clamped to
/// `[min_level, max_level]`.
///
/// `A = pi d^2 / 4`. `inflow` is in m^3/s (positive fills the tank) and `dt` is in s.
/// The level stays at a limit when the unclamped step would pass it. Checked first, in
/// order: [`Tank::check`], `level`, `inflow`, `dt`.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first bad field of `tank`; `level` when
/// it is not finite and in `[min_level, max_level]`; `inflow` when it is not finite;
/// `dt` when it is not finite and greater than 0; [`Error::NoValue`] when the level is
/// not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::model::Tank;
/// use ricemath_fluid_network::tank::tank_step;
/// // Test numbers: diameter 2 m (area = pi), level 1 m, inflow = pi m^3/s, dt = 1 s.
/// // 1 + pi * 1 / pi = 2, inside [0, 4]. A large inflow stops at the top level.
/// let tank: Tank<f64> = Tank {
///     elevation: 0.0,
///     init_level: 1.0,
///     min_level: 0.0,
///     max_level: 4.0,
///     diameter: 2.0,
/// };
/// let level = tank_step(&tank, 1.0, core::f64::consts::PI, 1.0).unwrap();
/// assert_eq!(level.to_bits(), 2.0_f64.to_bits());
/// let full = tank_step(&tank, 1.0, 100.0, 100.0).unwrap();
/// assert_eq!(full.to_bits(), 4.0_f64.to_bits());
/// ```
pub fn tank_step<T: Float>(tank: &Tank<T>, level: T, inflow: T, dt: T) -> Result<T, Error> {
    tank.check()?;
    check_level(tank, level)?;
    check_finite("inflow", inflow)?;
    check_positive("dt", dt)?;
    let new = level + inflow * dt / area(tank.diameter);
    let [clamped] = values([clamp_level(new, tank.min_level, tank.max_level)])?;
    Ok(clamped)
}

/// The demand multiplier at `time`: `factors[floor(time / step) mod len]`.
///
/// The index is `i = floor(time / step)`, then `m = i - len * floor(i / len)`. `m` is
/// exact for `i` below 2^24 in `f32` and 2^53 in `f64`. The factor is the value reached
/// by counting down `m` with a float (no cast and no slice index). Checked first, in
/// order: `factors` (not empty, each finite and not less than 0), `step` finite and
/// greater than 0, `time` finite and not less than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `factors`, `step` or `time` for the rule above;
/// [`Error::NoValue`] when the index or the factor is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::tank::pattern_factor;
/// // Test numbers: floor(25 / 10) = 2, and 2 mod 3 = 2, so the factor is 4.
/// // One period later (30 s) repeats it.
/// let factors = [1.0_f64, 2.0, 4.0];
/// let factor = pattern_factor(&factors, 10.0, 25.0).unwrap();
/// assert_eq!(factor.to_bits(), 4.0_f64.to_bits());
/// let again = pattern_factor(&factors, 10.0, 55.0).unwrap();
/// assert_eq!(again.to_bits(), factor.to_bits());
/// ```
pub fn pattern_factor<T: Float>(factors: &[T], step: T, time: T) -> Result<T, Error> {
    check_factors(factors)?;
    check_positive("step", step)?;
    check_non_negative("time", time)?;
    let i = (time / step).floor();
    let n = len_as_float(factors);
    let m = i - n * (i / n).floor();
    // `m` is in the pair so a non-finite index is `NoValue`, not the factor 0.
    let [_, factor] = values([m, factor_at(factors, m)])?;
    Ok(factor)
}
