//! Variable-area tanks in the extended-period run: each tank may have a piecewise-linear
//! volume curve of `(level, volume)` points. The level moves by explicit Euler or by the
//! explicit trapezoidal method (predictor and corrector, also called Heun).
//!
//! An empty curve means the cylindrical tank of [`Tank::diameter`]. A tank with a curve
//! does not use its diameter, but [`Tank::check`] still applies to it. A curve must cover
//! `[min_level, max_level]` of its tank. The new level is clamped to these limits.

use crate::eps::{EpsBuffers, EpsModel, EpsResults, check_lengths, check_model};
use crate::error::{Error, check_finite, invalid, values};
use crate::float::Float;
use crate::gga::gga_solve;
use crate::law::pipe_loss;
use crate::model::{FixedHead, Junction, Network, Options, Tank, work_len};
use crate::tank::{curve_tank_step, curve_tank_volume, pattern_factor, tank_step};

/// One explicit Euler volume balance step of a curve tank: the level at the volume
/// `V(level) + inflow * dt`, clamped to the curve ends.
///
/// # Usage
///
/// The same function as [`curve_tank_step`], with the method in its name. Levels in m,
/// `inflow` in m^3/s (positive fills), `dt` in s and greater than 0. The curve has at least
/// two points, strictly increasing; `level` is within the curve. Source: the mass balance
/// `dV/dt = q`; no source text was read.
///
/// # Errors
///
/// As [`curve_tank_step`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::eps_curve::curve_tank_step_euler;
/// assert_eq!(curve_tank_step_euler(&[[0.0, 0.0], [4.0, 8.0]], 1.0, 0.5, 4.0), Ok(2.0));
/// ```
///
/// # See also
///
/// [`curve_tank_step_trap`].
pub fn curve_tank_step_euler<T: Float>(
    curve: &[[T; 2]],
    level: T,
    inflow: T,
    dt: T,
) -> Result<T, Error> {
    curve_tank_step(curve, level, inflow, dt)
}

/// One trapezoidal volume balance step of a curve tank: the level at the volume
/// `V(level) + dt * (inflow_start + inflow_end) / 2`, clamped to the curve ends.
///
/// # Usage
///
/// Use when the inflow at both ends of the step is known. Levels in m, inflows in m^3/s
/// (positive fills), `dt` in s and greater than 0. The curve and `level` rules are those
/// of [`curve_tank_step`]. Source: the trapezoidal quadrature of `dV/dt = q`; no source
/// text was read.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `curve` or `level`, then `inflow_start`, `inflow_end`, `dt`;
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::eps_curve::curve_tank_step_trap;
/// let level = curve_tank_step_trap(&[[0.0, 0.0], [4.0, 8.0]], 1.0, 0.25, 0.75, 4.0);
/// assert_eq!(level, Ok(2.0));
/// ```
///
/// # See also
///
/// [`curve_tank_step_euler`], [`eps_run_curve_trap`].
pub fn curve_tank_step_trap<T: Float>(
    curve: &[[T; 2]],
    level: T,
    inflow_start: T,
    inflow_end: T,
    dt: T,
) -> Result<T, Error> {
    curve_tank_volume(curve, level)?;
    check_finite("inflow_start", inflow_start)?;
    check_finite("inflow_end", inflow_end)?;
    // Halves first, so that the mean of two large inflows does not overflow.
    let half = T::from_f64(0.5);
    curve_tank_step(curve, level, half * inflow_start + half * inflow_end, dt)
}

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

/// The new level of one tank, cylindrical (empty curve) or with a curve.
fn level_step<T: Float>(
    tank: &Tank<T>,
    curve: &[[T; 2]],
    level: T,
    inflow: T,
    dt: T,
) -> Result<T, Error> {
    if curve.is_empty() {
        return tank_step(tank, level, inflow, dt);
    }
    let new = curve_tank_step(curve, level, inflow, dt)?;
    Ok(if new < tank.min_level {
        tank.min_level
    } else if new > tank.max_level {
        tank.max_level
    } else {
        new
    })
}

/// The net flow into `node`.
fn net_inflow<T: Float>(model: &EpsModel<'_, T>, flows: &[T], node: usize) -> Result<T, Error> {
    let pairs = model.pipes.iter().zip(flows);
    let sum = pairs.fold(T::ZERO, |sum, (p, &q)| {
        let sum = if p.end == node { sum + q } else { sum };
        if p.start == node { sum - q } else { sum }
    });
    let [sum] = values([sum])?;
    Ok(sum)
}

/// The network with the tanks at `levels`.
fn solve_at<T: Float>(
    model: &EpsModel<'_, T>,
    options: &Options<T>,
    junctions: &[Junction<T>],
    fixed: &mut [FixedHead<T>],
    levels: impl Iterator<Item = Result<T, Error>>,
    work: &mut [T],
    results: (&mut [T], &mut [T]),
) -> Result<(), Error> {
    let tanks = model.tanks.iter().zip(levels);
    let all_heads = (model.reservoirs.iter().map(|r| Ok(r.head)))
        .chain(tanks.map(|(t, level)| level.map(|l| t.elevation + l)));
    for (node, head) in fixed.iter_mut().zip(all_heads) {
        let [head] = values([head?])?;
        *node = FixedHead { head };
    }
    let network = Network {
        junctions,
        fixed,
        pipes: model.pipes,
    };
    let loss = |k: usize, q| {
        let pipe = model.pipes.get(k);
        let pipe = pipe.ok_or_else(|| invalid("pipes", "no pipe with this index"))?;
        pipe_loss(model.law, pipe, q)
    };
    let (heads, flows) = results;
    gga_solve(&network, loss, options, work, heads, flows)?;
    Ok(())
}

/// The run of both methods. `spare` is `Some` for the trapezoidal method: `nj + np` values.
fn run<T: Float>(
    model: &EpsModel<'_, T>,
    curves: &[&[[T; 2]]],
    options: &Options<T>,
    buffers: EpsBuffers<'_, T>,
    results: EpsResults<'_, T>,
    trapezoidal: bool,
) -> Result<(), Error> {
    check_model(model, options)?;
    check_curves(model.tanks, curves)?;
    check_lengths(model, &buffers, &results)?;
    let (nj, nt, np) = (model.junctions.len(), model.tanks.len(), model.pipes.len());
    let (junctions, fixed) = (buffers.junctions, buffers.fixed);
    let extra = if trapezoidal { nj + np } else { 0 };
    let split = work_len(nj, np);
    if buffers.work.len() < split + extra {
        return Err(invalid("work", "wrong length"));
    }
    let (work, spare) = buffers.work.split_at_mut(split);
    let dt = model.hydraulic_step;
    let first_node = nj + model.reservoirs.len();
    let (mut heads, mut flows) = (results.heads, results.flows);
    let (mut level, mut later) = results.levels.split_at_mut(nt);
    for (value, tank) in level.iter_mut().zip(model.tanks) {
        *value = tank.init_level;
    }
    let mut counter = T::ZERO;
    for _ in 0..model.steps {
        let [time] = values([dt * counter])?;
        let factor = pattern_factor(model.pattern, model.pattern_step, time)?;
        for (now, base) in junctions.iter_mut().zip(model.junctions) {
            let [demand] = values([base.demand * factor])?;
            *now = Junction { demand, ..*base };
        }
        let (head_row, head_rest) = heads.split_at_mut(nj);
        let (flow_row, flow_rest) = flows.split_at_mut(np);
        let start = level.iter().map(|&l| Ok(l));
        solve_at(
            model,
            options,
            junctions,
            fixed,
            start,
            work,
            (&mut *head_row, &mut *flow_row),
        )?;
        let (next, rest) = later.split_at_mut(nt);
        if trapezoidal {
            let (spare_heads, spare_flows) = spare.split_at_mut(nj);
            let (spare_flows, _) = spare_flows.split_at_mut(np);
            let tanks = model.tanks.iter().zip(curves).zip(level.iter());
            let predicted = (first_node..)
                .zip(tanks)
                .map(|(node, ((tank, curve), &l))| {
                    level_step(tank, curve, l, net_inflow(model, flow_row, node)?, dt)
                });
            solve_at(
                model,
                options,
                junctions,
                fixed,
                predicted,
                work,
                (spare_heads, &mut *spare_flows),
            )?;
        }
        let tanks = model.tanks.iter().zip(curves).zip(level.iter());
        for (node, (((tank, curve), &old), new)) in (first_node..).zip(tanks.zip(next.iter_mut())) {
            let mut inflow = net_inflow(model, flow_row, node)?;
            if trapezoidal {
                let (_, end_flows) = spare.split_at(nj);
                let half = T::from_f64(0.5);
                inflow = half * inflow + half * net_inflow(model, end_flows, node)?;
            }
            *new = level_step(tank, curve, old, inflow, dt)?;
        }
        (level, later) = (next, rest);
        (heads, flows) = (head_rest, flow_rest);
        counter = counter + T::ONE;
    }
    Ok(())
}

/// [`eps_run`](crate::eps_run) with variable-area tanks and the explicit Euler level step.
///
/// # Usage
///
/// `curves` has one `(level m, volume m^3)` slice per tank, in tank order; an empty slice
/// means the cylindrical tank. A curve has at least two points, finite, not negative,
/// strictly increasing, and covers `[min_level, max_level]`. The model, buffers, results
/// and units are those of [`eps_run`](crate::eps_run). The level step is that of
/// [`curve_tank_step_euler`]. Source of the method: the extended period simulation of the
/// EPANET 2 Users Manual (Rossman 2000), written from memory; no source text was read.
///
/// # Errors
///
/// As [`eps_run`](crate::eps_run), and [`Error::InvalidInput`] `curves`, checked after the
/// model and before the lengths.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::eps_curve::eps_run_curve_euler;
/// use ricemath_fluid_network::law::Law;
/// use ricemath_fluid_network::{EpsBuffers, EpsModel, EpsResults};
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
/// # See also
///
/// [`eps_run_curve_trap`], [`eps_run`](crate::eps_run).
pub fn eps_run_curve_euler<T: Float>(
    model: &EpsModel<'_, T>,
    curves: &[&[[T; 2]]],
    options: &Options<T>,
    buffers: EpsBuffers<'_, T>,
    results: EpsResults<'_, T>,
) -> Result<(), Error> {
    run(model, curves, options, buffers, results, false)
}

/// [`eps_run`](crate::eps_run) with variable-area tanks and the trapezoidal level step.
///
/// # Usage
///
/// Each step solves the network at the start levels, predicts the end levels by explicit
/// Euler, solves again at these levels with the same demands, and moves each tank by the
/// mean of the two inflows. The results hold the heads and flows of the first solve.
/// Inputs are those of [`eps_run_curve_euler`], but `buffers.work` needs
/// [`work_len`]`(nj, np) + nj + np` values. Source of the method: the explicit trapezoidal
/// (Heun) rule for ordinary differential equations; no source text was read.
///
/// # Errors
///
/// As [`eps_run_curve_euler`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::eps_curve::eps_run_curve_trap;
/// use ricemath_fluid_network::law::Law;
/// use ricemath_fluid_network::{EpsBuffers, EpsModel, EpsResults};
/// use ricemath_fluid_network::{FixedHead, Junction, Options, Pipe, Tank};
/// // Test numbers: a constant demand gives the same level as the Euler method.
/// let junctions = [Junction { elevation: 0.0, demand: 0.01 }];
/// let tanks = [Tank { elevation: 20.0, init_level: 3.0, min_level: 0.0,
///     max_level: 4.0, diameter: 2.0 }];
/// let pipes = [Pipe { start: 1, end: 0, length: 100.0, diameter: 0.3,
///     roughness: 120.0, minor_loss: 0.0, open: true }];
/// let model = EpsModel { junctions: &junctions, reservoirs: &[], tanks: &tanks,
///     pipes: &pipes, law: Law::HazenWilliams, pattern: &[1.0],
///     pattern_step: 100.0, hydraulic_step: 100.0, steps: 1 };
/// let curve = [[0.0, 0.0], [4.0, 8.0]];
/// let (mut work, mut step, mut fixed) = ([0.0; 6], junctions, [FixedHead { head: 0.0 }]);
/// let (mut heads, mut flows, mut levels) = ([0.0; 1], [0.0; 1], [0.0; 2]);
/// eps_run_curve_trap(&model, &[&curve], &Options::standard(),
///     EpsBuffers { work: &mut work, junctions: &mut step, fixed: &mut fixed },
///     EpsResults { heads: &mut heads, flows: &mut flows, levels: &mut levels }).unwrap();
/// assert!((levels[1] - 2.5_f64).abs() < 1e-9);
/// ```
///
/// # See also
///
/// [`eps_run_curve_euler`], [`curve_tank_step_trap`].
pub fn eps_run_curve_trap<T: Float>(
    model: &EpsModel<'_, T>,
    curves: &[&[[T; 2]]],
    options: &Options<T>,
    buffers: EpsBuffers<'_, T>,
    results: EpsResults<'_, T>,
) -> Result<(), Error> {
    run(model, curves, options, buffers, results, true)
}
