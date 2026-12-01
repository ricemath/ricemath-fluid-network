//! The steady-state solve of a pipe network by the global gradient method (Todini and
//! Pilati): the junction heads and the pipe flows.
//!
//! Status: planned. Row `GGA-SOLVE` writes this module and its test file `tests/gga.rs`, and
//! sets `status: implemented` in `spec/gga.yaml`. Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the equations, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn gga_solve<T: Float, F: FnMut(usize, T) -> Result<[T; 2], Error>>(
//!     net: &Network<'_, T>, loss: F, options: &Options<T>, work: &mut [T],
//!     heads: &mut [T], flows: &mut [T]) -> Result<Stats<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/gga.yaml` | `gga_solve` | `values.tsv gga_solve` |
//!
//! `loss(k, q)` gives `[h, dh/dq]` of pipe `k` at the flow `q` (for example
//! `crate::headloss::hazen_williams_loss`, or `crate::law::pipe_loss`); the solver calls it
//! only for open pipes, and returns its error unchanged. The model types are in
//! `crate::model`; `heads` gets one head per junction, `flows` one flow per pipe (0 for a
//! closed pipe), `work` holds at least `crate::model::work_len(junctions, pipes)` values.
//!
//! Input rules (checked first, in this order): `net.check()` (names `junctions`, `fixed`,
//! `pipes`); `options.check()` (`options`); `crate::model::check_slices(net, work, heads,
//! flows)` (`work`, `heads`, `flows`). A junction without a path through open pipes to a
//! fixed-head node: `Error::Singular { junction }` (from `crate::linalg::ldlt_solve`). No
//! stop after `options.max_iterations` iterations: `Error::NoConvergence`. A head or flow
//! that is not finite: `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `assemble` and `gga`; the order of the sums
//! matters). `nj` junctions; node `n` has the head `H[n]` (the unknown for a junction, the
//! given head for a fixed-head node).
//!
//! ```text
//! 0. Work layout: A = work[0 .. nj*nj] (row-major), F = work[nj*nj .. nj*nj + nj],
//!    P and Y = the next two runs of `pipes` values.
//! 1. Start flows: q[k] = crate::model::area(d[k]) (1 m/s) for an open pipe, 0 for a closed
//!    pipe. last = +infinity.
//! 2. For iteration it = 1, 2, ..., max_iterations:
//!    a. For each open pipe k in order: [h, g] = loss(k, q[k])?. gmax = the largest g
//!       (start 0). floor = max(gmax * sqrt(eps), MIN_POSITIVE).
//!       p[k] = 1 / max(g, floor); y[k] = p[k] * h.
//!    b. A = 0; F[j] = -demand[j]. For each open pipe k in order, s = start, e = end,
//!       c = q[k] - y[k]:
//!         if s < nj: A[s][s] += p; F[s] -= c
//!         if e < nj: A[e][e] += p; F[e] += c
//!         if s < nj and e < nj: A[s][e] -= p; A[e][s] -= p
//!         else if s >= nj and e < nj: F[e] += p * H[s]
//!         else if e >= nj and s < nj: F[s] += p * H[e]
//!    c. crate::linalg::ldlt_solve(A, F)?; the junction heads are F.
//!    d. For each open pipe k in order: qn = (q[k] - y[k]) + p[k] * (H[s] - H[e]);
//!       dsum += |qn - q[k]|; qsum += |qn|; q[k] = qn (a closed pipe keeps 0).
//!    e. change = dsum / max(qsum, MIN_POSITIVE). Stop when change <= tolerance and
//!       last <= tolerance (two iterations in a row); else last = change.
//! 3. heads = F, flows = q; Stats { iterations: it, change }.
//! ```
//!
//! The update of step d is Newton's method on `h_k(q_k) = H_s - H_e` with the junction
//! continuity `inflow - outflow = demand` kept exact by the linear solve of step c. The
//! floor of step a only changes the path of the iteration, not its fixed point.
