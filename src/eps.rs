//! The extended-period simulation: a steady-state solve at each hydraulic time step, with
//! the junction demands scaled by a demand pattern and the tank levels moved by one explicit
//! step between the solves.
//!
//! Status: implemented. Row `EXTENDED-PERIOD`; tests are in `tests/eps.rs` and the spec is
//! `spec/eps.yaml`.
//!
//! Types and function to write (keep them exactly; the spec file holds the equations, the
//! input rules, the citations and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug)]
//! pub struct EpsModel<'a, T> { pub junctions: &'a [Junction<T>],
//!     pub reservoirs: &'a [FixedHead<T>], pub tanks: &'a [Tank<T>], pub pipes: &'a [Pipe<T>],
//!     pub law: Law<T>, pub pattern: &'a [T], pub pattern_step: T, pub hydraulic_step: T,
//!     pub steps: usize }
//! #[derive(Debug)]
//! pub struct EpsBuffers<'b, T> { pub work: &'b mut [T], pub junctions: &'b mut [Junction<T>],
//!     pub fixed: &'b mut [FixedHead<T>] }
//! #[derive(Debug)]
//! pub struct EpsResults<'r, T> { pub heads: &'r mut [T], pub flows: &'r mut [T],
//!     pub levels: &'r mut [T] }
//! pub fn eps_run<T: Float>(model: &EpsModel<'_, T>, options: &Options<T>,
//!     buffers: EpsBuffers<'_, T>, results: EpsResults<'_, T>) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/eps.yaml` | `eps_run` | `values.tsv eps_run` |
//!
//! Nodes: junctions `0 .. nj`, then the reservoirs, then the tanks (`Law` is
//! `crate::law::Law`). Sizes: `buffers.work` at least `crate::model::work_len(nj, np)`,
//! `buffers.junctions` `nj`, `buffers.fixed` `nr + nt`; `results.heads` `steps * nj` (step
//! `s`, junction `j` at `s * nj + j`), `results.flows` `steps * np`, `results.levels`
//! `(steps + 1) * nt` (the level at the start of each step, then the final level).
//!
//! Input rules (checked first, in this order): each tank `Tank::check` (`tanks`); the
//! network of step 0 (junctions, reservoirs and tanks as fixed heads, pipes) by
//! `Network::check` (`junctions`, `fixed`, `pipes`); `pattern` not empty, each value finite
//! and not less than 0 (`pattern`); `hydraulic_step`, `pattern_step` finite and greater
//! than 0 (by name); `steps` at least 1 (`steps`); `options.check()`; the buffer and result
//! lengths (by field name, for example `work`, `heads`, `levels`). The errors of the solve
//! come back unchanged.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, function `eps_run`):
//!
//! ```text
//! level[i] = tanks[i].init_level; counter = 0 (a float, +1 each step)
//! for s in 0 .. steps:
//!   time = hydraulic_step * counter; f = crate::tank::pattern_factor(pattern, pattern_step,
//!     time); buffers.junctions[j] = { elevation, demand: demand[j] * f };
//!   buffers.fixed = reservoir heads, then tanks[i].elevation + level[i];
//!   record level into results.levels row s;
//!   crate::gga::gga_solve(network, |k, q| crate::law::pipe_loss(law, &pipes[k], q),
//!     options, work, heads row s, flows row s)
//!   for each tank i (node n = nj + nr + i): inflow = 0; for each pipe k in order:
//!     if end == n: inflow += q[k]; if start == n: inflow -= q[k];
//!     level[i] = crate::tank::tank_step(&tanks[i], level[i], inflow, hydraulic_step)
//! record the final levels into results.levels row steps
//! ```
//!
//! Scope of release 0.1: fixed steps (no intermediate step when a tank fills or empties);
//! a full or empty tank keeps its level at the limit and its pipes stay open.

use crate::error::{Error, check_non_negative, check_positive, invalid, values};
use crate::float::Float;
use crate::gga::gga_solve;
use crate::law::{Law, pipe_loss};
use crate::model::{FixedHead, Junction, Network, Options, Pipe, Tank, work_len};
use crate::tank::{clamp_level, curve_tank_step, pattern_factor, tank_step};

/// The model of an extended-period run (m, m^3/s, s).
#[derive(Clone, Copy, Debug)]
pub struct EpsModel<'a, T> {
    /// The junctions with their base demands.
    pub junctions: &'a [Junction<T>],
    /// The reservoirs.
    pub reservoirs: &'a [FixedHead<T>],
    /// The tanks.
    pub tanks: &'a [Tank<T>],
    /// The pipes.
    pub pipes: &'a [Pipe<T>],
    /// The head loss law of every pipe.
    pub law: Law<T>,
    /// The repeating demand multipliers.
    pub pattern: &'a [T],
    /// The duration of one pattern value.
    pub pattern_step: T,
    /// The duration of one hydraulic step.
    pub hydraulic_step: T,
    /// The number of hydraulic steps.
    pub steps: usize,
}

/// The caller storage that a run works in.
#[derive(Debug)]
pub struct EpsBuffers<'b, T> {
    /// At least [`work_len`]`(nj, np)` values.
    pub work: &'b mut [T],
    /// `nj` junctions.
    pub junctions: &'b mut [Junction<T>],
    /// `nr + nt` fixed-head nodes.
    pub fixed: &'b mut [FixedHead<T>],
}

/// The result slices of a run.
#[derive(Debug)]
pub struct EpsResults<'r, T> {
    /// `steps * nj` heads: step `s`, junction `j` at `s * nj + j`.
    pub heads: &'r mut [T],
    /// `steps * np` flows: step `s`, pipe `k` at `s * np + k`.
    pub flows: &'r mut [T],
    /// `(steps + 1) * nt` levels: at the start of each step, then the final ones.
    pub levels: &'r mut [T],
}

/// The rules of [`Network::check`] for the network of step 0, applied here because the
/// buffer that joins reservoirs and tanks is not yet checked.
fn check_network<T: Float>(model: &EpsModel<'_, T>) -> Result<(), Error> {
    let mut junctions = model.junctions.iter();
    if !junctions.all(|j| j.elevation.is_finite() && j.demand.is_finite()) {
        return Err(invalid("junctions", "elevation and demand must be finite"));
    }
    let fixed = model.reservoirs.len() + model.tanks.len();
    let reservoirs = model.reservoirs.iter().map(|r| r.head);
    let tanks = model.tanks.iter().map(|t| t.elevation + t.init_level);
    if fixed == 0 || !reservoirs.chain(tanks).all(Float::is_finite) {
        return Err(invalid("fixed", "needs a node, each with a finite head"));
    }
    let nodes = model.junctions.len() + fixed;
    let pipe_ok = |p: &Pipe<T>| {
        let shape = [p.length, p.diameter, p.roughness];
        let positive = shape.iter().all(|&v| v.is_finite() && v > T::ZERO);
        let minor = p.minor_loss.is_finite() && p.minor_loss >= T::ZERO;
        p.start < nodes && p.end < nodes && p.start != p.end && positive && minor
    };
    if model.pipes.is_empty() || !model.pipes.iter().all(pipe_ok) {
        return Err(invalid("pipes", "needs a pipe, each with valid fields"));
    }
    Ok(())
}

/// The input rules of the model and the options, in the order of the module doc.
fn check_model<T: Float>(model: &EpsModel<'_, T>, options: &Options<T>) -> Result<(), Error> {
    if !model.tanks.iter().all(|t| t.check().is_ok()) {
        return Err(invalid("tanks", "each tank must pass Tank::check"));
    }
    check_network(model)?;
    let factor_ok = |&f: &T| check_non_negative("pattern", f).is_ok();
    if model.pattern.is_empty() || !model.pattern.iter().all(factor_ok) {
        return Err(invalid("pattern", "needs values, finite and not below 0"));
    }
    check_positive("hydraulic_step", model.hydraulic_step)?;
    check_positive("pattern_step", model.pattern_step)?;
    if model.steps == 0 {
        return Err(invalid("steps", "must be at least 1"));
    }
    options.check()
}

/// The buffer and result lengths, by field name.
fn check_lengths<T: Float>(
    model: &EpsModel<'_, T>,
    buffers: &EpsBuffers<'_, T>,
    results: &EpsResults<'_, T>,
) -> Result<(), Error> {
    let (nj, nt, np) = (model.junctions.len(), model.tanks.len(), model.pipes.len());
    let steps = model.steps;
    let levels = steps.checked_add(1).and_then(|r| r.checked_mul(nt));
    let fits = [
        ("work", buffers.work.len() >= work_len(nj, np)),
        ("junctions", buffers.junctions.len() == nj),
        ("fixed", buffers.fixed.len() == model.reservoirs.len() + nt),
        ("heads", Some(results.heads.len()) == steps.checked_mul(nj)),
        ("flows", Some(results.flows.len()) == steps.checked_mul(np)),
        ("levels", Some(results.levels.len()) == levels),
    ];
    match fits.into_iter().find(|&(_, fit)| !fit) {
        Some((name, _)) => Err(invalid(name, "wrong length")),
        None => Ok(()),
    }
}

/// Runs a network through time and gives the heads, flows and tank levels at each step. Use it
/// to see a day of changing demand and of tank filling.
///
/// Runs the network over `model.steps` fixed hydraulic steps of length `dt`.
///
/// At step `s` each demand is the base demand times
/// `pattern_factor(pattern, pattern_step, dt * s)` and each tank is a fixed head
/// `elevation + level`. [`gga_solve`] gives the heads and flows, then
/// `level' = clamp(level + inflow * dt / A, min_level, max_level)` ([`tank_step`]), with
/// the net `inflow` of the tank and `A = pi d^2 / 4`.
///
/// Checked first, in order: each tank (`tanks`); the network of step 0 (`junctions`,
/// `fixed`, `pipes`); `pattern`; `hydraulic_step`; `pattern_step`; `steps`; `options`;
/// the lengths `work`, `junctions`, `fixed`, `heads`, `flows`, `levels` (see
/// [`EpsBuffers`] and [`EpsResults`]).
///
/// # Usage
///
/// For heads, flows and tank levels over time; for one steady state use [`gga_solve`].
/// SI: m, m^3/s, s. `steps` >= 1; both time steps > 0; `pattern` not empty, values >= 0.
/// Size the slices as [`EpsBuffers`] and [`EpsResults`] say. Do not give time steps in hours.
/// A full or empty tank keeps its level at the limit and its pipes stay open.
///
/// # Errors
///
/// [`Error::InvalidInput`] with a name above. Errors of [`gga_solve`] and of the law come
/// back unchanged. [`Error::NoValue`] when a time, demand, tank head or inflow is not
/// finite. After an error the buffers and results hold partial values.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{EpsBuffers, EpsModel, EpsResults, eps_run};
/// use ricemath_fluid_network::law::Law;
/// use ricemath_fluid_network::{FixedHead, Junction, Options, Pipe, Tank};
/// // Test numbers: a tank of area pi feeds a demand of 0.01 pi for 10 s: 0.1 m less.
/// let junctions = [Junction { elevation: 0.0, demand: 0.01 * core::f64::consts::PI }];
/// let tanks = [Tank { elevation: 20.0, init_level: 3.0, min_level: 0.0,
///     max_level: 4.0, diameter: 2.0 }];
/// let pipes = [Pipe { start: 1, end: 0, length: 100.0, diameter: 0.3,
///     roughness: 120.0, minor_loss: 0.0, open: true }];
/// let model = EpsModel { junctions: &junctions, reservoirs: &[], tanks: &tanks,
///     pipes: &pipes, law: Law::HazenWilliams, pattern: &[1.0],
///     pattern_step: 10.0, hydraulic_step: 10.0, steps: 1 };
/// let (mut work, mut step, mut fixed) = ([0.0; 4], junctions, [FixedHead { head: 0.0 }]);
/// let (mut heads, mut flows, mut levels) = ([0.0; 1], [0.0; 1], [0.0; 2]);
/// eps_run(&model, &Options::standard(),
///     EpsBuffers { work: &mut work, junctions: &mut step, fixed: &mut fixed },
///     EpsResults { heads: &mut heads, flows: &mut flows, levels: &mut levels }).unwrap();
/// assert!((levels[1] - 2.9).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Each step uses [`pattern_factor`], [`gga_solve`] (with [`pipe_loss`] as the loss rule) and
/// [`tank_step`]. Size the work buffer with [`work_len`].
///
/// # See also
///
/// - [`gga_solve`]: one steady solve.
/// - [`tank_step`]: one explicit level step of one tank.
/// - [`pattern_factor`]: the demand multiplier at a time.
/// # References
/// - No outside source: the method is defined or derived in the method section.
/// - Method: docs/methods/eps.md#eps_run
/// - Gap: no source was read and no derivation is written.
pub fn eps_run<T: Float>(
    model: &EpsModel<'_, T>,
    options: &Options<T>,
    buffers: EpsBuffers<'_, T>,
    results: EpsResults<'_, T>,
) -> Result<(), Error> {
    run(model, &[], options, buffers, results, false)
}

/// The new level of one tank, cylindrical (empty curve) or with a curve, within its limits.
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
    Ok(clamp_level(new, tank.min_level, tank.max_level))
}

/// The net flow into `node`.
fn net_inflow<T: Float>(pipes: &[Pipe<T>], flows: &[T], node: usize) -> Result<T, Error> {
    let sum = pipes.iter().zip(flows).fold(T::ZERO, |sum, (p, &q)| {
        let sum = if p.end == node { sum + q } else { sum };
        if p.start == node { sum - q } else { sum }
    });
    let [sum] = values([sum])?;
    Ok(sum)
}

/// Solves the network with the tanks at `levels`.
fn solve_at<T: Float>(
    model: &EpsModel<'_, T>,
    options: &Options<T>,
    buffers: (&[Junction<T>], &mut [FixedHead<T>], &mut [T]),
    levels: impl Iterator<Item = Result<T, Error>>,
    heads: &mut [T],
    flows: &mut [T],
) -> Result<(), Error> {
    let (junctions, fixed, work) = buffers;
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
    gga_solve(&network, loss, options, work, heads, flows)?;
    Ok(())
}

/// The run of every method. A missing or empty curve is a cylindrical tank; `trapezoidal`
/// needs `nj + np` more work values.
pub(crate) fn run<T: Float>(
    model: &EpsModel<'_, T>,
    curves: &[&[[T; 2]]],
    options: &Options<T>,
    buffers: EpsBuffers<'_, T>,
    results: EpsResults<'_, T>,
    trapezoidal: bool,
) -> Result<(), Error> {
    check_model(model, options)?;
    check_lengths(model, &buffers, &results)?;
    let (nj, nt, np) = (model.junctions.len(), model.tanks.len(), model.pipes.len());
    let (junctions, fixed) = (buffers.junctions, buffers.fixed);
    let split = work_len(nj, np);
    if trapezoidal && buffers.work.len() < split + nj + np {
        return Err(invalid("work", "wrong length"));
    }
    let (work, spare) = buffers.work.split_at_mut(split);
    let dt = model.hydraulic_step;
    let first = nj + model.reservoirs.len();
    let curve = |i: usize| curves.get(i).copied().unwrap_or_default();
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
        let shared = (&*junctions, &mut *fixed, &mut *work);
        solve_at(model, options, shared, start, head_row, flow_row)?;
        if trapezoidal {
            let (end_heads, end_flows) = spare.split_at_mut(nj);
            let tanks = model.tanks.iter().zip(level.iter()).enumerate();
            let predicted = tanks.map(|(i, (tank, &l))| {
                let inflow = net_inflow(model.pipes, flow_row, first + i)?;
                level_step(tank, curve(i), l, inflow, dt)
            });
            let shared = (&*junctions, &mut *fixed, &mut *work);
            let end_flows = end_flows.split_at_mut(np).0;
            solve_at(model, options, shared, predicted, end_heads, end_flows)?;
        }
        let (next, rest) = later.split_at_mut(nt);
        let tanks = model.tanks.iter().zip(level.iter()).zip(next.iter_mut());
        for (i, ((tank, &old), new)) in tanks.enumerate() {
            let mut inflow = net_inflow(model.pipes, flow_row, first + i)?;
            if trapezoidal {
                // Halves first, so that the mean of two large inflows does not overflow.
                let half = T::from_f64(0.5);
                let end = net_inflow(model.pipes, spare.split_at(nj).1, first + i)?;
                inflow = half * inflow + half * end;
            }
            *new = level_step(tank, curve(i), old, inflow, dt)?;
        }
        (level, later) = (next, rest);
        (heads, flows) = (head_rest, flow_rest);
        counter = counter + T::ONE;
    }
    Ok(())
}

#[cfg(test)]
mod mutation_tests {
    use super::{EpsModel, check_network};
    use crate::{Error, FixedHead, Junction, Law, Pipe, Tank};

    fn check_junctions(model: &EpsModel<'_, f64>) {
        for junction in [
            Junction {
                elevation: f64::NAN,
                demand: 1.0,
            },
            Junction {
                elevation: 0.0,
                demand: f64::NAN,
            },
        ] {
            let bad = [junction];
            let bad_model = EpsModel {
                junctions: &bad,
                ..*model
            };
            assert!(matches!(
                check_network(&bad_model),
                Err(Error::InvalidInput {
                    name: "junctions",
                    ..
                })
            ));
        }
    }

    fn check_tank_heads(model: &EpsModel<'_, f64>) {
        let base = model.tanks[0];
        let tanks = [Tank {
            elevation: 1e200,
            init_level: 1e200,
            max_level: 1e200,
            ..base
        }];
        let valid = EpsModel {
            tanks: &tanks,
            ..*model
        };
        assert_eq!(check_network(&valid), Ok(()));
        let tanks = [Tank {
            elevation: f64::MAX,
            init_level: f64::MAX,
            ..base
        }];
        let overflow = EpsModel {
            tanks: &tanks,
            ..*model
        };
        assert!(matches!(
            check_network(&overflow),
            Err(Error::InvalidInput { name: "fixed", .. })
        ));
    }

    #[test]
    fn network_checks_each_field_before_buffer_validation() {
        // Given a valid network, when one field violates its boundary, then
        // the early network check names that field without needing any buffers.
        let junctions = [Junction {
            elevation: 0.0,
            demand: 1.0,
        }];
        let reservoirs = [FixedHead { head: 4.0 }];
        let tanks = [Tank {
            elevation: 2.0,
            init_level: 1.0,
            min_level: 0.0,
            max_level: 2.0,
            diameter: 1.0,
        }];
        let pipes = [Pipe {
            start: 0,
            end: 2,
            length: 1.0,
            diameter: 1.0,
            roughness: 1.0,
            minor_loss: 0.0,
            open: true,
        }];
        let model = EpsModel {
            junctions: &junctions,
            reservoirs: &reservoirs,
            tanks: &tanks,
            pipes: &pipes,
            law: Law::HazenWilliams,
            pattern: &[1.0],
            pattern_step: 1.0,
            hydraulic_step: 1.0,
            steps: 1,
        };
        assert_eq!(check_network(&model), Ok(()));
        check_junctions(&model);
        for bad in [
            Pipe {
                start: 3,
                ..pipes[0]
            },
            Pipe { end: 3, ..pipes[0] },
            Pipe { end: 0, ..pipes[0] },
            Pipe {
                length: 0.0,
                ..pipes[0]
            },
            Pipe {
                length: f64::INFINITY,
                ..pipes[0]
            },
            Pipe {
                diameter: f64::NAN,
                ..pipes[0]
            },
            Pipe {
                minor_loss: -1.0,
                ..pipes[0]
            },
            Pipe {
                minor_loss: f64::INFINITY,
                ..pipes[0]
            },
        ] {
            let bad_pipes = [bad];
            let bad_model = EpsModel {
                pipes: &bad_pipes,
                ..model
            };
            assert!(matches!(
                check_network(&bad_model),
                Err(Error::InvalidInput { name: "pipes", .. })
            ));
        }
        check_tank_heads(&model);
    }
}
