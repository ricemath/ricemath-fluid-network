//! A sparse symmetric positive definite solver: Jacobi-preconditioned conjugate gradients
//! (PCG) on compressed sparse row (CSR) storage, in caller slices (no allocation).
//!
//! Method: Hestenes and Stiefel (1952), with the Jacobi preconditioner (citation locator:
//! missing). One iteration costs O(nnz). Row `i` holds the entries `row_ptr[i]..row_ptr[i + 1]`
//! of `col` and `val`; both triangles are stored, and each row has its diagonal entry.

use crate::error::{Error, invalid};
use crate::float::Float;

fn idx(a: &[usize], i: usize) -> usize {
    a.get(i).copied().unwrap_or(0)
}

/// The entries `(column, value)` of row `i`.
fn row<'a, T: Float>(
    rp: &[usize],
    col: &'a [usize],
    val: &'a [T],
    i: usize,
) -> impl Iterator<Item = (usize, T)> + 'a {
    let (lo, hi) = (idx(rp, i), idx(rp, i + 1));
    let cs = col.get(lo..hi).unwrap_or(&[]);
    let vs = val.get(lo..hi).unwrap_or(&[]);
    cs.iter().copied().zip(vs.iter().copied())
}

fn spmv<T: Float>(rp: &[usize], col: &[usize], val: &[T], v: &[T], y: &mut [T]) {
    for (i, yi) in y.iter_mut().enumerate() {
        *yi = row(rp, col, val, i).fold(T::ZERO, |s, (c, a)| {
            s + a * v.get(c).copied().unwrap_or(T::ZERO)
        });
    }
}

fn dot<T: Float>(a: &[T], b: &[T]) -> T {
    a.iter().zip(b).fold(T::ZERO, |s, (x, y)| s + *x * *y)
}

fn diagonal<T: Float>(rp: &[usize], col: &[usize], val: &[T], i: usize) -> T {
    row(rp, col, val, i)
        .filter(|e| e.0 == i)
        .fold(T::ZERO, |s, e| s + e.1)
}

fn check_csr<T: Float>(rp: &[usize], col: &[usize], val: &[T]) -> Result<(), Error> {
    let n = rp.len().saturating_sub(1);
    if idx(rp, 0) != 0 || !rp.windows(2).all(|w| w.first() <= w.get(1)) {
        return Err(invalid("row_ptr", "n + 1 values, from 0, not decreasing"));
    }
    if col.len() != idx(rp, n) || col.iter().any(|&c| c >= n) {
        return Err(invalid("col", "row_ptr[n] columns, each below n"));
    }
    let positive = (0..n).all(|i| diagonal(rp, col, val, i) > T::ZERO);
    if val.len() != col.len() || val.iter().any(|v| !v.is_finite()) || !positive {
        return Err(invalid(
            "val",
            "row_ptr[n] finite values, positive diagonals",
        ));
    }
    Ok(())
}

/// The stop rule of [`sparse_pcg_solve`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PcgStop<T> {
    /// Relative residual limit: stop when `|r| <= tol |b|`; finite and positive.
    pub tol: T,
    /// The most iterations; at least 1.
    pub max_iter: usize,
}

/// Solves `A x = b` for a symmetric positive definite sparse `A` by PCG (method `PCG`).
/// Returns the iterations done. `x` is the start guess on entry and the solution on return.
///
/// # Usage
///
/// `n = b.len()`; `row_ptr` has `n + 1` values from 0, not decreasing; `col` and `val` have
/// `row_ptr[n]` values, each column below `n`; every row has a positive diagonal entry. `work`
/// has at least `4 n` values. Stop when `|r| <= tol |b|` (2-norm). No units. The symmetry is
/// not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the bad argument (`row_ptr`, `col`, `val`, `x`, `work`, `tol`,
/// `max_iter`; `tol` covers both). [`Error::NoConvergence`] when the rule is not met in
/// `max_iter` steps or `p^T A p` is not positive.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::sparse::{PcgStop, sparse_pcg_solve};
/// // Test numbers: a 2 x 2 system in CSR form.
/// let (rp, col, val) = ([0usize, 2, 4], [0usize, 1, 0, 1], [4.0_f64, 1.0, 1.0, 3.0]);
/// let mut x = [0.0_f64; 2];
/// let mut work = [0.0_f64; 8];
/// let stop = PcgStop { tol: 1e-12, max_iter: 10 };
/// sparse_pcg_solve(&rp, &col, &val, &[1.0, 2.0], &mut x, &mut work, stop).unwrap();
/// assert!((4.0 * x[0] + x[1] - 1.0).abs() < 1e-10);
/// ```
///
/// # See also
///
/// - [`crate::linalg::ldlt_solve`]: dense direct solver.
pub fn sparse_pcg_solve<T: Float>(
    row_ptr: &[usize],
    col: &[usize],
    val: &[T],
    b: &[T],
    x: &mut [T],
    work: &mut [T],
    stop_rule: PcgStop<T>,
) -> Result<usize, Error> {
    let PcgStop { tol, max_iter } = stop_rule;
    let n = b.len();
    if row_ptr.len() != n + 1 {
        return Err(invalid("row_ptr", "n + 1 values, from 0, not decreasing"));
    }
    check_csr(row_ptr, col, val)?;
    if x.len() != n || x.iter().chain(b).any(|v| !v.is_finite()) {
        return Err(invalid("x", "n finite values"));
    }
    if work.len() < 4 * n {
        return Err(invalid("work", "at least 4 n values"));
    }
    if !(tol.is_finite() && tol > T::ZERO) || max_iter == 0 {
        return Err(invalid(
            "tol",
            "finite and positive, with max_iter at least 1",
        ));
    }
    let diag = |i: usize| diagonal(row_ptr, col, val, i);
    let (r, rest) = work.split_at_mut(n);
    let (z, rest) = rest.split_at_mut(n);
    let (p, rest) = rest.split_at_mut(n);
    let ap = rest.get_mut(..n).unwrap_or(&mut []);
    spmv(row_ptr, col, val, x, ap);
    for (i, ((ri, zi), (pi, bi))) in r
        .iter_mut()
        .zip(z.iter_mut())
        .zip(p.iter_mut().zip(b))
        .enumerate()
    {
        *ri = *bi - ap.get(i).copied().unwrap_or(T::ZERO);
        *zi = *ri / diag(i);
        *pi = *zi;
    }
    let mut rz = dot(r, z);
    let stop = tol * dot(b, b).sqrt();
    for it in 0..=max_iter {
        if dot(r, r).sqrt() <= stop {
            return Ok(it);
        }
        spmv(row_ptr, col, val, p, ap);
        let pap = dot(p, ap);
        if it == max_iter || pap <= T::ZERO || !pap.is_finite() {
            break;
        }
        let alpha = rz / pap;
        for (i, (xi, ri)) in x.iter_mut().zip(r.iter_mut()).enumerate() {
            *xi = *xi + alpha * p.get(i).copied().unwrap_or(T::ZERO);
            *ri = *ri - alpha * ap.get(i).copied().unwrap_or(T::ZERO);
        }
        for (i, zi) in z.iter_mut().enumerate() {
            *zi = r.get(i).copied().unwrap_or(T::ZERO) / diag(i);
        }
        let rz_new = dot(r, z);
        for (pi, zi) in p.iter_mut().zip(z.iter()) {
            *pi = *zi + rz_new / rz * *pi;
        }
        rz = rz_new;
    }
    Err(Error::NoConvergence {
        iterations: max_iter,
    })
}
