package fluidnetwork

// PcgStop is the stop rule of SparsePcgSolve: |r| <= Tol |b| (Tol finite, positive), at most MaxIter >= 1 iterations.
type PcgStop[T Float] struct {
	Tol     T
	MaxIter int
}

func csrRow[T Float](rowPtr, col []int, val []T, i int) (cols []int, vals []T) {
	return col[rowPtr[i]:rowPtr[i+1]], val[rowPtr[i]:rowPtr[i+1]]
}

func csrDiagonal[T Float](rowPtr, col []int, val []T, i int) T {
	var d T
	cs, vs := csrRow(rowPtr, col, val, i)
	for k, c := range cs {
		if c == i {
			d += vs[k]
		}
	}
	return d
}

func csrMul[T Float](rowPtr, col []int, val []T, v, y []T) {
	for i := range y {
		cs, vs := csrRow(rowPtr, col, val, i)
		var s T
		for k, c := range cs {
			s += vs[k] * v[c]
		}
		y[i] = s
	}
}

func dot[T Float](a, b []T) T {
	var s T
	for i := range a {
		s += a[i] * b[i]
	}
	return s
}

func checkCsr[T Float](rowPtr, col []int, val []T, n int) error {
	if len(rowPtr) != n+1 || rowPtr[0] != 0 {
		return &InvalidInputError{"row_ptr", "n + 1 values, from 0, not decreasing"}
	}
	for i := range n {
		if rowPtr[i] > rowPtr[i+1] {
			return &InvalidInputError{"row_ptr", "n + 1 values, from 0, not decreasing"}
		}
	}
	if len(col) != rowPtr[n] {
		return &InvalidInputError{"col", "row_ptr[n] columns, each below n"}
	}
	for _, c := range col {
		if c < 0 || c >= n {
			return &InvalidInputError{"col", "row_ptr[n] columns, each below n"}
		}
	}
	ok := len(val) == len(col)
	for _, v := range val {
		ok = ok && isFinite(v)
	}
	for i := 0; ok && i < n; i++ {
		ok = csrDiagonal(rowPtr, col, val, i) > 0
	}
	if !ok {
		return &InvalidInputError{"val", "row_ptr[n] finite values, positive diagonals"}
	}
	return nil
}

// SparsePcgSolve solves A x = b for a symmetric positive definite sparse A in CSR form by Jacobi-preconditioned conjugate gradients; it returns the iterations done. x is the start guess on entry and the solution on return; work holds at least 4 n values.
// Errors: InvalidInputError (row_ptr, col, val, x; x covers work, tol and max_iter); NoConvergenceError (rule not met, or p^T A p not positive).
func SparsePcgSolve[T Float](rowPtr, col []int, val, b, x, work []T, stop PcgStop[T]) (int, error) {
	n := len(b)
	if err := checkCsr(rowPtr, col, val, n); err != nil {
		return 0, err
	}
	ok := len(x) == n && len(work) >= 4*n && isFinite(stop.Tol) && stop.Tol > 0 && stop.MaxIter >= 1
	for i := 0; ok && i < n; i++ {
		ok = isFinite(x[i]) && isFinite(b[i])
	}
	if !ok {
		return 0, &InvalidInputError{"x", "n finite values; work 4 n; tol > 0; max_iter >= 1"}
	}
	r, z, p, ap := work[:n], work[n:2*n], work[2*n:3*n], work[3*n:4*n]
	diag := func(i int) T { return csrDiagonal(rowPtr, col, val, i) }
	csrMul(rowPtr, col, val, x, ap)
	for i := range n {
		r[i] = b[i] - ap[i]
		z[i] = r[i] / diag(i)
		p[i] = z[i]
	}
	rz := dot(r, z)
	limit := stop.Tol * sqrt(dot(b, b))
	for it := 0; it <= stop.MaxIter; it++ {
		if sqrt(dot(r, r)) <= limit {
			return it, nil
		}
		csrMul(rowPtr, col, val, p, ap)
		pap := dot(p, ap)
		if it == stop.MaxIter || !(pap > 0) || !isFinite(pap) {
			break
		}
		alpha := rz / pap
		for i := range n {
			x[i] += alpha * p[i]
			r[i] -= alpha * ap[i]
			z[i] = r[i] / diag(i)
		}
		next := dot(r, z)
		for i := range n {
			p[i] = z[i] + next/rz*p[i]
		}
		rz = next
	}
	return 0, &NoConvergenceError{stop.MaxIter}
}
