//! The dense symmetric solver of the crate: an LDL^T factorisation in a caller slice.
//!
//! Design point G6 (`PLAN.md`). The gradient solver (module `gga`) uses it for the head
//! equations; it is public for callers that assemble their own system. The float mirror of
//! the fixture generator (`tools/oracle/mirror.py`, `ldlt_solve`) follows the same order of
//! operations, so keep it. The method follows the LDL^T solver of the ricemath-frame seed
//! (same author).
//!
//! The matrix is `n x n` in row-major order in the first `n * n` values of `a`; only the
//! lower triangle and the diagonal are read. The factorisation overwrites the lower triangle
//! with `L` (unit diagonal, not stored), the diagonal with `D` and the upper triangle with the
//! products `L[j][k] * D[k]`. The pivot test: `D[j] > PIVOT_ULPS * eps * A[j][j]` (the
//! original diagonal value), else the matrix is not positive definite at `j` (a junction
//! without a path to a fixed head).

use crate::error::{Error, invalid};
use crate::float::Float;

/// The pivot limit in units of `eps` times the original diagonal value.
pub const PIVOT_ULPS: f64 = 1024.0;

/// The value at `i` (the callers check every length first; 0 is never used).
fn get<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or(T::ZERO)
}

/// Sets the value at `i` (the callers check every length first).
fn set<T: Float>(a: &mut [T], i: usize, v: T) {
    if let Some(x) = a.get_mut(i) {
        *x = v;
    }
}

/// Solves a small system of linear equations `A x = b` when `A` is symmetric and positive
/// definite. [`gga_solve`](crate::gga::gga_solve) uses it to find the junction heads.
///
/// Solves `A x = b` for a symmetric positive definite `A` (`n = b.len()`,
/// `a.len() >= n * n`). On return `b` holds `x` and `a` holds the factors.
///
/// # Usage
///
/// For a small dense system; for a pipe network use [`gga_solve`](crate::gga_solve).
/// `a` is symmetric positive definite, row-major, at least `n * n` values, `n = b.len()`.
/// No units. Both slices are overwritten: do not reuse `a` as the matrix after the call.
///
/// # Errors
///
/// [`Error::InvalidInput`] `a` when `a.len() < n * n`; [`Error::Singular`] with
/// `junction = j` (the row in this system) when the pivot of row `j` fails the test of the
/// module doc.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_network::linalg::ldlt_solve;
/// let mut a = [4.0_f64, 2.0, 2.0, 3.0];
/// let mut b = [6.0_f64, 5.0];
/// ldlt_solve(&mut a, &mut b).unwrap();
/// assert!((b[0] - 1.0).abs() < 1e-15 && (b[1] - 1.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Call it yourself only for a small dense system of your own. For a pipe network use
/// [`gga_solve`](crate::gga::gga_solve). Method: the [Cholesky
/// decomposition](https://en.wikipedia.org/wiki/Cholesky_decomposition).
///
/// # See also
///
/// - [`gga_solve`](crate::gga_solve): builds and solves the head equations.
/// # References
/// - No outside source: defined or derived in the method section.
/// - Method: `docs/methods/linalg.md#ldlt_solve`
pub fn ldlt_solve<T: Float>(a: &mut [T], b: &mut [T]) -> Result<(), Error> {
    let n = b.len();
    if a.len() < n * n {
        return Err(invalid("a", "must hold at least n * n values"));
    }
    if (0..n).any(|i| !get(b, i).is_finite() || (0..=i).any(|j| !get(a, i * n + j).is_finite())) {
        return Err(invalid("a", "the matrix and the right side must be finite"));
    }
    let limit = T::from_f64(PIVOT_ULPS) * T::EPSILON;
    for j in 0..n {
        let mut d = get(a, j * n + j);
        for k in 0..j {
            let v = get(a, j * n + k) * get(a, k * n + k);
            set(a, k * n + j, v);
            d = d - get(a, j * n + k) * v;
        }
        // NaN fails the test too.
        let pivot_ok = d > limit * get(a, j * n + j);
        if !pivot_ok {
            return Err(Error::Singular { junction: j });
        }
        set(a, j * n + j, d);
        for i in j + 1..n {
            let mut s = get(a, i * n + j);
            for k in 0..j {
                s = s - get(a, i * n + k) * get(a, k * n + j);
            }
            set(a, i * n + j, s / d);
        }
    }
    for i in 0..n {
        let mut s = get(b, i);
        for k in 0..i {
            s = s - get(a, i * n + k) * get(b, k);
        }
        set(b, i, s);
    }
    for i in (0..n).rev() {
        let mut s = get(b, i) / get(a, i * n + i);
        for k in i + 1..n {
            s = s - get(a, k * n + i) * get(b, k);
        }
        set(b, i, s);
    }
    if b.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(Error::NoValue {
            reason: "a result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::ldlt_solve;
    use crate::error::Error;
    use crate::float::Float;

    fn close<T: Float>(a: T, b: f64, tol: f64) -> bool {
        (a.to_f64() - b).abs() <= tol
    }

    #[test]
    fn solves_a_symmetric_positive_definite_system() {
        // A = [[4, 2, 0], [2, 5, 1], [0, 1, 3]], x = [1, -2, 3], b = A x.
        let mut a = [4.0_f64, 2.0, 0.0, 2.0, 5.0, 1.0, 0.0, 1.0, 3.0];
        let mut b = [0.0_f64, -5.0, 7.0];
        assert_eq!(ldlt_solve(&mut a, &mut b), Ok(()));
        for (x, want) in b.iter().zip([1.0, -2.0, 3.0]) {
            assert!(close(*x, want, 1e-14), "{x}");
        }
        let mut a = [4.0_f32, 2.0, 0.0, 2.0, 5.0, 1.0, 0.0, 1.0, 3.0];
        let mut b = [0.0_f32, -5.0, 7.0];
        assert_eq!(ldlt_solve(&mut a, &mut b), Ok(()));
        for (x, want) in b.iter().zip([1.0, -2.0, 3.0]) {
            assert!(close(*x, want, 1e-5), "{x}");
        }
    }

    #[test]
    fn reads_only_the_lower_triangle() {
        let mut a = [2.0_f64, 99.0, 1.0, 2.0];
        let mut b = [3.0_f64, 3.0];
        assert_eq!(ldlt_solve(&mut a, &mut b), Ok(()));
        assert!(close(b[0], 1.0, 1e-15) && close(b[1], 1.0, 1e-15));
    }

    #[test]
    fn reports_the_failed_pivot() {
        // Singular: the second row is the first row.
        let mut a = [1.0_f64, 1.0, 1.0, 1.0];
        let mut b = [1.0_f64, 1.0];
        assert_eq!(
            ldlt_solve(&mut a, &mut b),
            Err(Error::Singular { junction: 1 })
        );
        let mut a = [-1.0_f32];
        let mut b = [1.0_f32];
        assert_eq!(
            ldlt_solve(&mut a, &mut b),
            Err(Error::Singular { junction: 0 })
        );
        let mut a = [f64::NAN];
        let mut b = [1.0_f64];
        assert_eq!(
            ldlt_solve(&mut a, &mut b),
            Err(Error::Singular { junction: 0 })
        );
        let mut a: [f64; 0] = [];
        let mut b: [f64; 0] = [];
        assert_eq!(ldlt_solve(&mut a, &mut b), Ok(()));
        let mut a = [1.0_f64; 3];
        let mut b = [1.0_f64; 2];
        assert!(matches!(
            ldlt_solve(&mut a, &mut b),
            Err(Error::InvalidInput { name: "a", .. })
        ));
    }
}
