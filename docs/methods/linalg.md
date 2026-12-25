# Methods: linalg

## ldlt_solve

Solves A x = b for a symmetric positive definite A stored as a dense n by n array (n = b.len(), `a.len() >= n*n`, else `InvalidInput` named `a`). Steps: factor A = L D L^T in place, column by column; for column j the pivot is d = a_jj - sum_k l_jk^2 d_k. If d is not greater than `PIVOT_ULPS * eps * a_jj` (a NaN fails too), the error is `Singular { junction: j }`. Then forward substitution with L, division by D, and back substitution with L^T; b holds x at the end. The method follows the seed of the same author; no outside source was read and no derivation is written; gap.
