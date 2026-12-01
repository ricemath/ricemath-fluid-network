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
use crate::tank::{pattern_factor, tank_step};

/// The model of an extended-period run. Units: m, m^3/s, s.
#[derive(Clone, Copy, Debug)]
pub struct EpsModel<'a, T> {
    /// The junctions with their base demands (nodes `0 .. nj`).
    pub junctions: &'a [Junction<T>],
    /// The reservoirs (the nodes after the junctions).
    pub reservoirs: &'a [FixedHead<T>],
    /// The tanks (the nodes after the reservoirs).
    pub tanks: &'a [Tank<T>],
    /// The pipes.
    pub pipes: &'a [Pipe<T>],
    /// The head loss law of every pipe.
    pub law: Law<T>,
    /// The demand multipliers, repeated; each finite and not less than 0.
    pub pattern: &'a [T],
    /// The duration of one pattern value (s).
    pub pattern_step: T,
    /// The duration of one hydraulic step (s).
    pub hydraulic_step: T,
    /// The number of hydraulic steps, at least 1.
    pub steps: usize,
}

/// The caller storage that a run works in.
#[derive(Debug)]
pub struct EpsBuffers<'b, T> {
    /// At least [`work_len`]`(nj, np)` values.
    pub work: &'b mut [T],
    /// `nj` junctions (the demands of one step).
    pub junctions: &'b mut [Junction<T>],
    /// `nr + nt` fixed-head nodes (the reservoirs, then the tanks of one step).
    pub fixed: &'b mut [FixedHead<T>],
}

/// The result slices of a run.
#[derive(Debug)]
pub struct EpsResults<'r, T> {
    /// `steps * nj` heads: step `s`, junction `j` at `s * nj + j`.
    pub heads: &'r mut [T],
    /// `steps * np` flows: step `s`, pipe `k` at `s * np + k`.
    pub flows: &'r mut [T],
    /// `(steps + 1) * nt` levels: the level at the start of each step, then the final one.
    pub levels: &'r mut [T],
}

/// The checks of [`Network::check`] for the network of step 0. Its fixed heads are the
/// reservoirs and the tanks, which are not yet in one slice: the buffer lengths are not
/// checked at this point.
fn check_network<T: Float>(model: &EpsModel<'_, T>) -> Result<(), Error> {
    let junction_ok = |j: &Junction<T>| j.elevation.is_finite() && j.demand.is_finite();
    if !model.junctions.iter().all(junction_ok) {
        return Err(invalid("junctions", "elevation and demand must be finite"));
    }
    let fixed = model.reservoirs.len() + model.tanks.len();
    if fixed == 0
        || !model.reservoirs.iter().all(|r| r.head.is_finite())
        || !model
            .tanks
            .iter()
            .all(|t| (t.elevation + t.init_level).is_finite())
    {
        return Err(invalid(
            "fixed",
            "must hold at least one node, each with a finite head",
        ));
    }
    let nodes = model.junctions.len() + fixed;
    let pipe_ok = |p: &Pipe<T>| {
        p.start < nodes
            && p.end < nodes
            && p.start != p.end
            && check_positive("pipes", p.length).is_ok()
            && check_positive("pipes", p.diameter).is_ok()
            && check_positive("pipes", p.roughness).is_ok()
            && check_non_negative("pipes", p.minor_loss).is_ok()
    };
    if model.pipes.is_empty() || !model.pipes.iter().all(pipe_ok) {
        return Err(invalid(
            "pipes",
            "must hold at least one pipe; nodes in range and different; length, \
             diameter, roughness > 0; minor_loss >= 0",
        ));
    }
    Ok(())
}

/// The input rules of the model and the options, in the order of the module doc.
fn check_model<T: Float>(model: &EpsModel<'_, T>, options: &Options<T>) -> Result<(), Error> {
    for tank in model.tanks {
        tank.check()
            .map_err(|_| invalid("tanks", "each tank must pass Tank::check"))?;
    }
    check_network(model)?;
    if model.pattern.is_empty() {
        return Err(invalid("pattern", "must hold at least one value"));
    }
    for &factor in model.pattern {
        check_non_negative("pattern", factor)?;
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
    if buffers.work.len() < work_len(nj, np) {
        return Err(invalid("work", "must hold at least work_len values"));
    }
    if buffers.junctions.len() != nj {
        return Err(invalid("junctions", "must hold one value per junction"));
    }
    if buffers.fixed.len() != model.reservoirs.len() + nt {
        return Err(invalid(
            "fixed",
            "must hold one value per reservoir and tank",
        ));
    }
    if Some(results.heads.len()) != steps.checked_mul(nj) {
        return Err(invalid("heads", "must hold steps * junctions values"));
    }
    if Some(results.flows.len()) != steps.checked_mul(np) {
        return Err(invalid("flows", "must hold steps * pipes values"));
    }
    let rows = steps.checked_add(1);
    if Some(results.levels.len()) != rows.and_then(|r| r.checked_mul(nt)) {
        return Err(invalid("levels", "must hold (steps + 1) * tanks values"));
    }
    Ok(())
}

/// The net flow into `node`: the sum over the pipes, in their order.
fn net_inflow<T: Float>(pipes: &[Pipe<T>], flows: &[T], node: usize) -> T {
    let mut inflow = T::ZERO;
    for (pipe, &q) in pipes.iter().zip(flows) {
        if pipe.end == node {
            inflow = inflow + q;
        }
        if pipe.start == node {
            inflow = inflow - q;
        }
    }
    inflow
}

/// Runs the network over `model.steps` fixed hydraulic steps of length `dt`.
///
/// At step `s` the time is `t = dt * s` and each demand is the base demand times
/// `f = pattern_factor(pattern, pattern_step, t)`. Each tank is a fixed head
/// `elevation + level`. [`gga_solve`] gives the heads and flows, then each level moves by
/// `level' = clamp(level + inflow * dt / A, min_level, max_level)` ([`tank_step`]), with
/// `inflow` the net flow into the tank and `A = pi d^2 / 4`.
///
/// Checked first, in order: each tank (`tanks`); the network of step 0 (`junctions`,
/// `fixed`, `pipes`); `pattern`; `hydraulic_step`; `pattern_step`; `steps`; `options`;
/// then the slice lengths `work` (at least [`work_len`]), `junctions` (`nj`), `fixed`
/// (`nr + nt`), `heads` (`steps * nj`), `flows` (`steps * np`) and `levels`
/// (`(steps + 1) * nt`). No intermediate step is made when a tank fills or empties: its
/// level stays at the limit and its pipes stay open.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the rule above. The errors of [`gga_solve`]
/// and of the head loss law come back unchanged. [`Error::NoValue`] when a time, demand,
/// tank head or tank inflow is not finite in the type. After an error the buffers and
/// results hold partial values.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::eps::{EpsBuffers, EpsModel, EpsResults, eps_run};
/// use ricemath_fluid_network::law::Law;
/// use ricemath_fluid_network::{FixedHead, Junction, Options, Pipe, Tank};
/// // Test numbers: one tank (area pi) feeds one junction, so the flow is the demand
/// // 0.01 pi, and in 10 s the level falls by 0.1 m.
/// let demand = 0.01 * core::f64::consts::PI;
/// let junctions = [Junction { elevation: 0.0, demand }];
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
/// assert!((flows[0] - demand).abs() < 1e-12);
/// assert!((levels[1] - 2.9).abs() < 1e-12);
/// ```
pub fn eps_run<T: Float>(
    model: &EpsModel<'_, T>,
    options: &Options<T>,
    buffers: EpsBuffers<'_, T>,
    results: EpsResults<'_, T>,
) -> Result<(), Error> {
    check_model(model, options)?;
    check_lengths(model, &buffers, &results)?;
    let (nj, nt, np) = (model.junctions.len(), model.tanks.len(), model.pipes.len());
    let first_tank = nj + model.reservoirs.len();
    let EpsBuffers {
        work,
        junctions,
        fixed,
    } = buffers;
    let EpsResults {
        mut heads,
        mut flows,
        levels,
    } = results;
    let (mut level, mut later) = levels.split_at_mut(nt);
    for (value, tank) in level.iter_mut().zip(model.tanks) {
        *value = tank.init_level;
    }
    let mut counter = T::ZERO;
    for _ in 0..model.steps {
        let [time] = values([model.hydraulic_step * counter])?;
        let factor = pattern_factor(model.pattern, model.pattern_step, time)?;
        for (now, base) in junctions.iter_mut().zip(model.junctions) {
            let [demand] = values([base.demand * factor])?;
            *now = Junction {
                elevation: base.elevation,
                demand,
            };
        }
        let tank_heads = model.tanks.iter().zip(level.iter());
        let all_heads = model
            .reservoirs
            .iter()
            .map(|r| r.head)
            .chain(tank_heads.map(|(t, &l)| t.elevation + l));
        for (node, head) in fixed.iter_mut().zip(all_heads) {
            let [head] = values([head])?;
            *node = FixedHead { head };
        }
        let network = Network {
            junctions,
            fixed,
            pipes: model.pipes,
        };
        let (head_row, head_rest) = heads.split_at_mut(nj);
        let (flow_row, flow_rest) = flows.split_at_mut(np);
        let loss = |k: usize, q| {
            let pipe = model
                .pipes
                .get(k)
                .ok_or_else(|| invalid("pipes", "no pipe with this index"))?;
            pipe_loss(model.law, pipe, q)
        };
        gga_solve(&network, loss, options, work, head_row, flow_row)?;
        let (next, rest) = later.split_at_mut(nt);
        let tanks = model.tanks.iter().zip(level.iter()).zip(next.iter_mut());
        for (node, ((tank, &old), new)) in (first_tank..).zip(tanks) {
            let [inflow] = values([net_inflow(model.pipes, flow_row, node)])?;
            *new = tank_step(tank, old, inflow, model.hydraulic_step)?;
        }
        (level, later) = (next, rest);
        (heads, flows) = (head_rest, flow_rest);
        counter = counter + T::ONE;
    }
    Ok(())
}
