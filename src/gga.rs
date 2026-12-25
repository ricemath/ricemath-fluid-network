//! The steady-state solve of a pipe network by the global gradient method (Todini and
//! Pilati): the junction heads and the pipe flows.
//!
//! Status: implemented. Row `GGA-SOLVE`; tests are in `tests/gga.rs` and the spec is
//! `spec/gga.yaml`.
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

use crate::error::{Error, values};
use crate::float::Float;
use crate::linalg::ldlt_solve;
use crate::model::{Network, Options, Stats, area, check_slices};

fn get<T: Float>(v: &[T], i: usize) -> T {
    v.get(i).copied().unwrap_or(T::ZERO)
}

fn add<T: Float>(v: &mut [T], i: usize, x: T) {
    if let Some(value) = v.get_mut(i) {
        *value = *value + x;
    }
}

fn head<T: Float>(net: &Network<'_, T>, heads: &[T], node: usize) -> T {
    if node < heads.len() {
        get(heads, node)
    } else {
        net.fixed
            .get(node - heads.len())
            .map_or(T::ZERO, |f| f.head)
    }
}

fn assemble<T: Float>(net: &Network<'_, T>, a: &mut [T], f: &mut [T], p: &[T], y: &[T], q: &[T]) {
    let n = f.len();
    a.fill(T::ZERO);
    for (rhs, j) in f.iter_mut().zip(net.junctions) {
        *rhs = -j.demand;
    }
    for (k, pipe) in net.pipes.iter().enumerate().filter(|(_, pipe)| pipe.open) {
        let (s, e) = (pipe.start, pipe.end);
        let (pk, c) = (get(p, k), get(q, k) - get(y, k));
        if s < n {
            add(a, s * n + s, pk);
            add(f, s, -c);
        }
        if e < n {
            add(a, e * n + e, pk);
            add(f, e, c);
        }
        if s < n && e < n {
            add(a, s * n + e, -pk);
            add(a, e * n + s, -pk);
        } else if s >= n && e < n {
            add(f, e, pk * head(net, f, s));
        } else if e >= n && s < n {
            add(f, s, pk * head(net, f, e));
        }
    }
}

fn slopes<T: Float, F: FnMut(usize, T) -> Result<[T; 2], Error>>(
    net: &Network<'_, T>,
    loss: &mut F,
    q: &[T],
    p: &mut [T],
    y: &mut [T],
) -> Result<(), Error> {
    let mut largest = T::ZERO;
    for (k, ((pipe, slope), h)) in net
        .pipes
        .iter()
        .zip(p.iter_mut())
        .zip(y.iter_mut())
        .enumerate()
    {
        if pipe.open {
            let [hk, g] = values(loss(k, get(q, k))?)?;
            *slope = g;
            *h = hk;
            if g > largest {
                largest = g;
            }
        }
    }
    let floor = largest * T::EPSILON.sqrt();
    let floor = if floor > T::MIN_POSITIVE {
        floor
    } else {
        T::MIN_POSITIVE
    };
    for ((pipe, slope), h) in net.pipes.iter().zip(p).zip(y) {
        if pipe.open {
            *slope = T::ONE / if *slope > floor { *slope } else { floor };
            *h = *slope * *h;
        }
    }
    Ok(())
}

/// Finds the head at each junction and the flow in each pipe of a network, for one moment in
/// time. Use it to see how water spreads in a network when the demands are known.
///
/// Solves `h_k(q_k) = H_start - H_end` and junction continuity by `A H = F`.
///
/// Checks the network, options, then work and output lengths in that order. Open pipes
/// start at 1 m/s; closed pipes carry zero. Uses caller storage only and the iteration
/// order and derivative floor of the module documentation.
///
/// # Usage
///
/// For one steady state; for patterns and tanks over time use [`eps_run`](crate::eps_run).
/// `net` in m and m^3/s; `loss(k, q)` returns `[h, dh/dq]`, as [`pipe_loss`](crate::pipe_loss) does.
/// `work` needs [`work_len`](crate::work_len) values; `heads` one per junction, `flows` one per pipe.
/// Each junction needs a path through open pipes to a fixed head. Node numbers: junctions first.
///
/// # Errors
///
/// Returns input errors from the network, options and slice checks, loss closure errors
/// unchanged, `Singular` for a failed head-system pivot, `NoValue` for nonfinite results,
/// or `NoConvergence` when the iteration limit is reached.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::{FixedHead, Junction, Network, Options, Pipe};
/// use ricemath_fluid_network::gga_solve;
/// let j = [Junction { elevation: 0.0, demand: 0.125_f64 }];
/// let f = [FixedHead { head: 1.0 }];
/// let p = [Pipe { start: 1, end: 0, length: 1.0, diameter: 1.0,
///     roughness: 1.0, minor_loss: 0.0, open: true }];
/// let net = Network { junctions: &j, fixed: &f, pipes: &p };
/// let (mut work, mut heads, mut flows) = ([0.0; 4], [0.0; 1], [0.0; 1]);
/// gga_solve(&net, |_, q| Ok([q, 1.0]), &Options::standard(),
///     &mut work, &mut heads, &mut flows).unwrap();
/// assert!((flows[0] - 0.125).abs() < 1e-15);
/// assert!((heads[0] - 0.875).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Make the loss rule with [`pipe_loss`](crate::law::pipe_loss). Size `work` with
/// [`work_len`](crate::model::work_len) and check it with [`check_slices`]. To follow a network
/// through time, use [`eps_run`](crate::eps::eps_run). Method: the [Newton's
/// method](https://en.wikipedia.org/wiki/Newton%27s_method).
///
/// # See also
///
/// - [`eps_run`](crate::eps_run): repeats this solve over time.
/// - [`pipe_loss`](crate::pipe_loss): the loss of one pipe, for the closure.
/// - [`ldlt_solve`]: the linear solve inside.
/// # References
/// - Todini and Pilati (1988), algorithm; locator: missing; not read by the authors; the formula is used as published elsewhere.
/// - Method: `docs/methods/gga.md#gga_solve`
/// - Gap: method of a paper that nobody here read.
pub fn gga_solve<T: Float, F: FnMut(usize, T) -> Result<[T; 2], Error>>(
    net: &Network<'_, T>,
    mut loss: F,
    options: &Options<T>,
    work: &mut [T],
    heads: &mut [T],
    flows: &mut [T],
) -> Result<Stats<T>, Error> {
    net.check()?;
    options.check()?;
    check_slices(net, work, heads, flows)?;
    let n = heads.len();
    let (a, rest) = work.split_at_mut(n * n);
    let (f, rest) = rest.split_at_mut(n);
    let (p, rest) = rest.split_at_mut(flows.len());
    let (y, _) = rest.split_at_mut(flows.len());
    for (q, pipe) in flows.iter_mut().zip(net.pipes) {
        *q = if pipe.open {
            area(pipe.diameter)
        } else {
            T::ZERO
        };
        values([*q])?;
    }
    let mut last = T::from_f64(f64::INFINITY);
    for iterations in 1..=options.max_iterations {
        slopes(net, &mut loss, flows, p, y)?;
        assemble(net, a, f, p, y, flows);
        ldlt_solve(a, f)?;
        for h in f.iter().copied() {
            values([h])?;
        }
        let (mut dsum, mut qsum) = (T::ZERO, T::ZERO);
        for (k, (pipe, q)) in net.pipes.iter().zip(flows.iter_mut()).enumerate() {
            if pipe.open {
                let [qn] = values([(*q - get(y, k))
                    + get(p, k) * (head(net, f, pipe.start) - head(net, f, pipe.end))])?;
                dsum = dsum + (qn - *q).abs();
                qsum = qsum + qn.abs();
                *q = qn;
            }
        }
        let [change] = values([dsum
            / if qsum > T::MIN_POSITIVE {
                qsum
            } else {
                T::MIN_POSITIVE
            }])?;
        if change <= options.tolerance && last <= options.tolerance {
            heads.copy_from_slice(f);
            return Ok(Stats { iterations, change });
        }
        last = change;
    }
    Err(Error::NoConvergence {
        iterations: options.max_iterations,
    })
}

#[cfg(test)]
mod mutation_tests {
    use super::{assemble, slopes};
    use crate::{FixedHead, Junction, Network, Pipe};

    fn pipe(start: usize, end: usize) -> Pipe<f64> {
        Pipe {
            start,
            end,
            length: 1.0,
            diameter: 1.0,
            roughness: 1.0,
            minor_loss: 0.0,
            open: true,
        }
    }

    #[test]
    fn first_fixed_node_contributes_head_in_both_directions() {
        // Given two junctions and the first fixed node, when assembling either
        // orientation, then the diagonal and fixed-head forcing are exact.
        let junctions = [Junction {
            elevation: 0.0,
            demand: 0.0,
        }; 2];
        let fixed = [FixedHead { head: 8.0 }];
        for pipes in [[pipe(2, 0)], [pipe(0, 2)]] {
            let net = Network {
                junctions: &junctions,
                fixed: &fixed,
                pipes: &pipes,
            };
            let (mut a, mut f) = ([0.0; 4], [0.0; 2]);
            assemble(&net, &mut a, &mut f, &[2.0], &[0.0], &[0.0]);
            assert_eq!(
                a.map(f64::to_bits),
                [2.0_f64, 0.0, 0.0, 0.0].map(f64::to_bits)
            );
            assert_eq!(f.map(f64::to_bits), [16.0_f64, -0.0].map(f64::to_bits));
        }
    }

    #[test]
    fn fixed_node_adds_nothing_past_the_matrix() {
        // Given a matrix slice with spare room and a pipe that starts or ends at the
        // first fixed node, when assembling, then only the junction diagonal is written.
        let junctions = [Junction {
            elevation: 0.0,
            demand: 0.0,
        }; 2];
        let fixed = [FixedHead { head: 8.0 }];
        for pipes in [[pipe(2, 0)], [pipe(0, 2)]] {
            let net = Network {
                junctions: &junctions,
                fixed: &fixed,
                pipes: &pipes,
            };
            let (mut a, mut f) = ([0.0_f64; 7], [0.0; 2]);
            assemble(&net, &mut a, &mut f, &[2.0], &[0.0], &[0.0]);
            assert_eq!(
                a.map(f64::to_bits),
                [2.0_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(f64::to_bits)
            );
        }
    }

    #[test]
    fn slope_floor_uses_largest_open_derivative() {
        // Given derivatives 4 and 0, when normalizing, then the second pipe
        // uses the documented sqrt(epsilon) floor of the first derivative.
        let pipes = [pipe(0, 1); 2];
        let fixed = [FixedHead { head: 0.0 }; 2];
        let net = Network {
            junctions: &[],
            fixed: &fixed,
            pipes: &pipes,
        };
        let (mut p, mut y) = ([0.0; 2], [0.0; 2]);
        assert_eq!(
            slopes(
                &net,
                &mut |k, _| Ok([2.0, if k == 0 { 4.0 } else { 0.0 }]),
                &[1.0; 2],
                &mut p,
                &mut y
            ),
            Ok(())
        );
        assert_eq!(
            p.map(f64::to_bits),
            [0.25_f64, 16_777_216.0].map(f64::to_bits)
        );
        assert_eq!(
            y.map(f64::to_bits),
            [0.5_f64, 33_554_432.0].map(f64::to_bits)
        );
    }
}

#[cfg(test)]
mod remaining_mutation_tests {
    use super::{assemble, slopes};
    use crate::{FixedHead, Junction, Network, Pipe};

    #[test]
    fn fixed_to_fixed_pipe_cannot_change_junction_equations() {
        // Given a junction and two fixed nodes, when a pipe joins the fixed nodes
        // in either direction, then the junction diagonal and forcing stay zero.
        let junctions = [Junction {
            elevation: 0.0_f64,
            demand: 0.0,
        }];
        let fixed = [FixedHead { head: 4.0 }, FixedHead { head: 8.0 }];
        for (start, end) in [(1, 2), (2, 1)] {
            let pipes = [Pipe {
                start,
                end,
                length: 1.0,
                diameter: 1.0,
                roughness: 1.0,
                minor_loss: 0.0,
                open: true,
            }];
            let net = Network {
                junctions: &junctions,
                fixed: &fixed,
                pipes: &pipes,
            };
            let (mut a, mut f) = ([99.0_f64], [99.0_f64]);
            assemble(&net, &mut a, &mut f, &[2.0], &[3.0], &[5.0]);
            assert_eq!(a.map(f64::to_bits), [0.0_f64.to_bits()]);
            assert_eq!(f.map(f64::to_bits), [(-0.0_f64).to_bits()]);
        }
    }

    #[test]
    fn equal_slopes_and_signed_zero_keep_the_positive_floor() {
        // Given equal derivatives (including signed zeros), when normalizing,
        // then ties use the same positive floor and give exact reciprocal weights.
        let pipes = [Pipe {
            start: 0,
            end: 1,
            length: 1.0_f64,
            diameter: 1.0,
            roughness: 1.0,
            minor_loss: 0.0,
            open: true,
        }; 2];
        let fixed = [FixedHead { head: 0.0 }; 2];
        let net = Network {
            junctions: &[],
            fixed: &fixed,
            pipes: &pipes,
        };
        // Powers of two make the floor and its reciprocal exact in binary64.
        let largest = libm::scalbn(1.0, -996);
        let reciprocal = libm::scalbn(1.0, 1022);
        for (g, expected) in [
            ([0.0, -0.0], [reciprocal; 2]),
            ([-0.0, 0.0], [reciprocal; 2]),
            ([largest, f64::MIN_POSITIVE], [1.0 / largest, reciprocal]),
        ] {
            let (mut p, mut y) = ([0.0_f64; 2], [0.0_f64; 2]);
            slopes(
                &net,
                &mut |k, _| Ok([0.0, g.get(k).copied().unwrap()]),
                &[0.0; 2],
                &mut p,
                &mut y,
            )
            .unwrap();
            assert_eq!(p.map(f64::to_bits), expected.map(f64::to_bits));
            assert_eq!(y.map(f64::to_bits), [0.0_f64.to_bits(); 2]);
        }
    }
}
