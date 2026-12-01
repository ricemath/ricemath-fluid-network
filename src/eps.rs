//! The extended-period simulation: a steady-state solve at each hydraulic time step, with
//! the junction demands scaled by a demand pattern and the tank levels moved by one explicit
//! step between the solves.
//!
//! Status: planned. Row `EXTENDED-PERIOD` writes this module and its test file
//! `tests/eps.rs`, and sets `status: implemented` in `spec/eps.yaml`. Nothing else is in this
//! file yet.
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
