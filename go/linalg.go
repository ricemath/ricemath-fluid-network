package fluidnetwork

// pivotUlps is the pivot limit in units of epsilon times the original
// diagonal value.
const pivotUlps = 1024.0

// LdltSolve solves A x = b for a symmetric positive definite A in place.
// n = len(b) and a holds at least n*n values, row-major; only the lower
// triangle and the diagonal are read. On return b holds x and a holds the
// factors: L below the diagonal (unit diagonal not stored), D on the
// diagonal and the products L[j][k]*D[k] above it. The pivot test is
// D[j] > pivotUlps*eps*A[j][j] (the original value). No units.
//
// It returns an InvalidInputError for a when len(a) < n*n, and a
// SingularError with the row j of the failed pivot.
func LdltSolve[T Float](a, b []T) error {
	n := len(b)
	if len(a) < n*n {
		return &InvalidInputError{"a", "must hold at least n * n values"}
	}
	limit := fromF64[T](pivotUlps) * epsilon[T]()
	for j := range n {
		d := a[j*n+j]
		for k := range j {
			v := T(a[j*n+k] * a[k*n+k])
			a[k*n+j] = v
			d -= T(a[j*n+k] * v)
		}
		pivotOK := d > T(limit*a[j*n+j]) // NaN fails the test too.
		if !pivotOK {
			return &SingularError{j}
		}
		a[j*n+j] = d
		for i := j + 1; i < n; i++ {
			s := a[i*n+j]
			for k := range j {
				s -= T(a[i*n+k] * a[k*n+j])
			}
			a[i*n+j] = s / d
		}
	}
	substitute(a, b)
	return nil
}

// substitute solves L D L^T x = b with the factors that LdltSolve made.
func substitute[T Float](a, b []T) {
	n := len(b)
	for i := range n {
		s := b[i]
		for k := range i {
			s -= T(a[i*n+k] * b[k])
		}
		b[i] = s
	}
	for i := n - 1; i >= 0; i-- {
		s := b[i] / a[i*n+i]
		for k := i + 1; k < n; k++ {
			s -= T(a[k*n+i] * b[k])
		}
		b[i] = s
	}
}
