//! Variable-area tanks in the extended-period run, by explicit Euler or trapezoidal (Heun)
//! level steps. A tank with a curve ignores [`Tank::diameter`]; [`Tank::check`] still applies.

use crate::eps::{EpsBuffers, EpsModel, EpsResults, run};
use crate::error::{Error, invalid};
use crate::float::Float;
use crate::model::{Options, Tank};
use crate::tank::curve_tank_volume;

/// One curve for each tank, each empty or valid over the level limits of its tank.
fn check_curves<T: Float>(tanks: &[Tank<T>], curves: &[&[[T; 2]]]) -> Result<(), Error> {
    let fits = |(tank, curve): (&Tank<T>, &&[[T; 2]])| {
        curve.is_empty()
            || (curve_tank_volume(curve, tank.min_level).is_ok()
                && curve_tank_volume(curve, tank.max_level).is_ok())
    };
    if curves.len() == tanks.len() && tanks.iter().zip(curves).all(fits) {
        Ok(())
    } else {
        Err(invalid(
            "curves",
            "needs one per tank, empty or valid over its level limits",
        ))
    }
}

/// Runs a network through time like [`eps_run`](crate::eps::eps_run), but for tanks whose area
/// changes with the level. You give a table of level and volume for each tank.
///
/// [`eps_run`](crate::eps_run) with variable-area tanks and the explicit Euler level step.
///
/// # Usage
///
/// `curves` has one `(level m, volume m^3)` slice per tank, in tank order; an empty slice
/// means the cylindrical tank. A curve has at least two points, finite, not negative,
/// strictly increasing, and covers `[min_level, max_level]`. The model, buffers, results
/// and units are those of [`eps_run`](crate::eps_run). Source of the method: the extended
/// period simulation of the EPANET 2 Users Manual (Rossman 2000), written from memory; no
/// source text was read.
///
/// # Errors
///
/// [`Error::InvalidInput`] `curves`, checked first, and the errors of
/// [`eps_run`](crate::eps_run).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::eps_curve::eps_run_curve_euler;
/// use ricemath_fluid_network::{EpsBuffers, EpsModel, EpsResults, Law};
/// use ricemath_fluid_network::{FixedHead, Junction, Options, Pipe, Tank};
/// // Test numbers: the tank feeds 0.01 m^3/s for 100 s from 2 m^2 of area: 0.5 m less.
/// let junctions = [Junction { elevation: 0.0, demand: 0.01 }];
/// let tanks = [Tank { elevation: 20.0, init_level: 3.0, min_level: 0.0,
///     max_level: 4.0, diameter: 2.0 }];
/// let pipes = [Pipe { start: 1, end: 0, length: 100.0, diameter: 0.3,
///     roughness: 120.0, minor_loss: 0.0, open: true }];
/// let model = EpsModel { junctions: &junctions, reservoirs: &[], tanks: &tanks,
///     pipes: &pipes, law: Law::HazenWilliams, pattern: &[1.0],
///     pattern_step: 100.0, hydraulic_step: 100.0, steps: 1 };
/// let curve = [[0.0, 0.0], [4.0, 8.0]];
/// let (mut work, mut step, mut fixed) = ([0.0; 4], junctions, [FixedHead { head: 0.0 }]);
/// let (mut heads, mut flows, mut levels) = ([0.0; 1], [0.0; 1], [0.0; 2]);
/// eps_run_curve_euler(&model, &[&curve], &Options::standard(),
///     EpsBuffers { work: &mut work, junctions: &mut step, fixed: &mut fixed },
///     EpsResults { heads: &mut heads, flows: &mut flows, levels: &mut levels }).unwrap();
/// assert!((levels[1] - 2.5_f64).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// Use [`eps_run`](crate::eps::eps_run) for plain round tanks. [`eps_run_curve_trap`] is the
/// same run with a more accurate level step. Method: the [Euler
/// method](https://en.wikipedia.org/wiki/Euler_method).
///
/// # See also
///
/// [`eps_run_curve_trap`], [`eps_run`](crate::eps_run).
/// # References
/// - No outside source: the method is defined or derived in the method section.
/// - Method: docs/methods/eps_curve.md#eps_run_curve_euler
/// - Gap: no source was read and no derivation is written.
pub fn eps_run_curve_euler<T: Float>(
    model: &EpsModel<'_, T>,
    curves: &[&[[T; 2]]],
    options: &Options<T>,
    buffers: EpsBuffers<'_, T>,
    results: EpsResults<'_, T>,
) -> Result<(), Error> {
    check_curves(model.tanks, curves)?;
    run(model, curves, options, buffers, results, false)
}

/// Runs a network through time with tanks of changing area, and moves the tank levels with a
/// more accurate step than [`eps_run_curve_euler`]. It
/// solves the network twice in each step.
///
/// [`eps_run_curve_euler`] with the trapezoidal level step.
///
/// # Usage
///
/// Each step solves the network at the start levels, predicts the end levels by explicit
/// Euler, solves again at these levels with the same demands, and moves each tank by the
/// mean of the two inflows. The results hold the heads and flows of the first solve.
/// `buffers.work` needs [`work_len`](crate::work_len)`(nj, np) + nj + np` values. Source
/// of the method: the explicit trapezoidal (Heun) rule; no source text was read.
///
/// # Errors
///
/// As [`eps_run_curve_euler`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::eps_curve::eps_run_curve_trap;
/// use ricemath_fluid_network::{EpsBuffers, EpsModel, EpsResults, Law, Options};
/// // Test numbers: a model without nodes is refused.
/// let model = EpsModel { junctions: &[], reservoirs: &[], tanks: &[], pipes: &[],
///     law: Law::HazenWilliams, pattern: &[1.0], pattern_step: 1.0,
///     hydraulic_step: 1.0, steps: 1 };
/// let result = eps_run_curve_trap::<f64>(&model, &[], &Options::standard(),
///     EpsBuffers { work: &mut [], junctions: &mut [], fixed: &mut [] },
///     EpsResults { heads: &mut [], flows: &mut [], levels: &mut [] });
/// assert!(result.is_err());
/// ```
///
/// # How it fits
///
/// [`eps_run_curve_euler`] is the faster, simpler step. [`eps_run`](crate::eps::eps_run) is the
/// run for plain round tanks. Method: the [Heun's
/// method](https://en.wikipedia.org/wiki/Heun%27s_method).
///
/// # See also
///
/// [`eps_run_curve_euler`].
/// # References
/// - No outside source: the method is defined or derived in the method section.
/// - Method: docs/methods/eps_curve.md#eps_run_curve_trap
/// - Gap: no source was read and no derivation is written.
pub fn eps_run_curve_trap<T: Float>(
    model: &EpsModel<'_, T>,
    curves: &[&[[T; 2]]],
    options: &Options<T>,
    buffers: EpsBuffers<'_, T>,
    results: EpsResults<'_, T>,
) -> Result<(), Error> {
    check_curves(model.tanks, curves)?;
    run(model, curves, options, buffers, results, true)
}
