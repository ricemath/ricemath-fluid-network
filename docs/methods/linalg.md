# Methods: linalg

## ldlt_solve

Derivation. For a symmetric positive definite A, write A = L D L^T with L unit lower triangular and D diagonal. Compare the entries column by column: a_jj = sum_k l_jk^2 d_k + d_j, so d_j = a_jj - sum_(k<j) l_jk^2 d_k; and for i > j, a_ij = sum_(k<j) l_ik l_jk d_k + l_ij d_j, so l_ij = (a_ij - sum_(k<j) l_ik l_jk d_k)/d_j. For positive definite A every leading minor is positive, so every d_j > 0 and no pivoting is needed. Solve A x = b by L y = b (forward), z = D^-1 y, L^T x = z (back). The code does this in place in the array `a` (n by n, n = b.len(), `a.len() >= n*n`, else `InvalidInput` named `a`). If the pivot d is not greater than `PIVOT_ULPS * eps * a_jj` (a NaN fails too), the error is `Singular { junction: j }`. b holds x at the end.
