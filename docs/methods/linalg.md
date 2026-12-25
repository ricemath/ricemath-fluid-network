# Methods: linalg

## ldlt_solve

Solves A x = b for a symmetric positive definite A of size n = b.len(), with A in the caller slice. Steps: factor A = L D L^T in place (row by row), then forward substitution, diagonal scaling and back substitution; b becomes x. A pivot that is not positive or not finite gives an error. The method follows the seed of the same author; no outside source was read; gap.
