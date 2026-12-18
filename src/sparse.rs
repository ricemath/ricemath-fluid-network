//! A sparse symmetric positive definite solver: Jacobi-preconditioned conjugate gradients
//! (PCG) on compressed sparse row (CSR) storage, in caller slices (no allocation).
//!
//! Method: Hestenes and Stiefel (1952), with the Jacobi preconditioner (citation locator:
//! missing). One iteration costs O(nnz). Row `i` holds the entries `row_ptr[i]..row_ptr[i + 1]`
//! of `col` and `val`; both triangles are stored, and each row has its diagonal entry.

use crate::error::{Error, invalid};
use crate::float::Float;

fn get<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or(T::ZERO)
}

fn idx(a: &[usize], i: usize) -> usize {
    a.get(i).copied().unwrap_or(0)
}

fn set<T: Float>(a: &mut [T], i: usize, v: T) {
    if let Some(x) = a.get_mut(i) {
        *x = v;
    }
}

fn spmv<T: Float>(row_ptr: &[usize], col: &[usize], val: &[T], v: &[T], y: &mut [T]) {
    for i in 0..y.len() {
        let mut s = T::ZERO;
        for k in idx(row_ptr, i)..idx(row_ptr, i + 1) {
            s = s + get(val, k) * get(v, idx(col, k));
        }
        set(y, i, s);
    }
}

fn dot<T: Float>(a: &[T], b: &[T]) -> T {
    let mut s = T::ZERO;
    for i in 0..a.len() {
        s = s + get(a, i) * get(b, i);
    }
    s
}

fn diagonal<T: Float>(row_ptr: &[usize], col: &[usize], val: &[T], i: usize) -> T {
    let mut d = T::ZERO;
    for k in idx(row_ptr, i)..idx(row_ptr, i + 1) {
        if idx(col, k) == i {
            d = d + get(val, k);
        }
    }
    d
}

fn check_csr<T: Float>(row_ptr: &[usize], col: &[usize], val: &[T]) -> Result<(), Error> {
    let n = row_ptr.len().saturating_sub(1);
    let ordered = row_ptr.windows(2).all(|w| w.first() <= w.get(1));
    if idx(row_ptr, 0) != 0 || !ordered {
        return Err(invalid("row_ptr", "n + 1 values, from 0, not decreasing"));
    }
    if col.len() != idx(row_ptr, n) || col.iter().any(|&c| c >= n) {
        return Err(invalid("col", "row_ptr[n] columns, each below n"));
    }
    let positive = (0..n).all(|i| diagonal(row_ptr, col, val, i) > T::ZERO);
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
    let mut rz = T::ZERO;
    for i in 0..n {
        set(r, i, get(b, i) - get(ap, i));
        set(z, i, get(r, i) / diag(i));
        set(p, i, get(z, i));
        rz = rz + get(r, i) * get(z, i);
    }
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
        let mut rz_new = T::ZERO;
        for i in 0..n {
            set(x, i, get(x, i) + alpha * get(p, i));
            set(r, i, get(r, i) - alpha * get(ap, i));
            set(z, i, get(r, i) / diag(i));
            rz_new = rz_new + get(r, i) * get(z, i);
        }
        for i in 0..n {
            set(p, i, get(z, i) + rz_new / rz * get(p, i));
        }
        rz = rz_new;
    }
    Err(Error::NoConvergence {
        iterations: max_iter,
    })
}
