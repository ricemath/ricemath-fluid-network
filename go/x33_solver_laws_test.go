package fluidnetwork

import (
	"errors"
	"math"
	"testing"
)

func relDiff(a, b float64) float64 { return math.Abs(a-b) / math.Abs(b) }

func x33Name(err error) string {
	var e *InvalidInputError
	if errors.As(err, &e) {
		return e.Name
	}
	if errors.Is(err, ErrNoConvergence) {
		return "noconv"
	}
	return "none"
}

func TestRoundedHazenWilliamsMatchesFormulaAndExactForm(t *testing.T) {
	q, l, d, c := 0.05, 800.0, 0.2, 110.0
	r, err := HazenWilliamsLossRhw(q, l, d, c)
	if err != nil {
		t.Fatal(err)
	}
	want := 10.67 * l * math.Pow(q, 1.852) / (math.Pow(c, 1.852) * math.Pow(d, 4.87))
	if relDiff(r[0], want) > 1e-13 || relDiff(r[1], 1.852*want/q) > 1e-13 {
		t.Fatalf("got %v want %v", r, want)
	}
	exact, err := HazenWilliamsLoss(q, l, d, c)
	if err != nil {
		t.Fatal(err)
	}
	if relDiff(r[0], exact[0]) > 0.01 {
		t.Fatalf("rounded %v far from exact %v", r[0], exact[0])
	}
	neg, err := HazenWilliamsLossRhw(-q, l, d, c)
	if err != nil {
		t.Fatal(err)
	}
	if neg[0] != -r[0] {
		t.Fatal("sign")
	}
	if z, err := HazenWilliamsLossRhw(0.0, l, d, c); err != nil || z != [2]float64{} {
		t.Fatalf("zero flow: %v %v", z, err)
	}
	if _, err := HazenWilliamsLossRhw(1.0, 0, 1, 1); x33Name(err) != "length" {
		t.Fatal(err)
	}
	if _, err := HazenWilliamsLossRhw(1.0, 1, 1, 0); x33Name(err) != "c" {
		t.Fatal(err)
	}
}

func TestColebrookLossSatisfiesEquationSlopeAndContinuity(t *testing.T) {
	l, d, k, nu := 500.0, 0.3, 1e-4, 1e-6
	a := math.Pi * d * d / 4
	loss := func(q float64) [2]float64 {
		r, err := DarcyWeisbachLossCw(q, l, d, k, nu)
		if err != nil {
			t.Fatal(err)
		}
		return r
	}
	for _, q := range []float64{0.05, 0.1, 0.4} {
		r := loss(q)
		v, eps := q/a, q*1e-6
		y := math.Sqrt(l * v * v / (2 * 9.80665 * d * r[0]))
		if math.Abs(y+2*math.Log10(k/d/3.7+2.51*y*nu/(v*d))) > 1e-9 {
			t.Fatalf("equation at %v", q)
		}
		if relDiff(r[1], (loss(q + eps)[0]-loss(q - eps)[0])/(2*eps)) > 1e-5 {
			t.Fatalf("slope at %v", q)
		}
	}
	for _, re := range []float64{2000, 4000} {
		qOf := func(re float64) float64 { return re * nu * a / d }
		if relDiff(loss(qOf(re * (1 - 1e-9)))[0], loss(qOf(re * (1 + 1e-9)))[0]) > 1e-6 {
			t.Fatalf("continuity at %v", re)
		}
	}
	if _, err := DarcyWeisbachLossCw(1.0, 1, 1, 0, 0); x33Name(err) != "viscosity" {
		t.Fatal(err)
	}
}

func pcgSystem(n int) (rp, col []int, val, b []float64) {
	rp = make([]int, 1, n+1)
	for i := range n {
		for j := max(i-7, 0); j < min(n, i+8); j++ {
			var v float64
			switch dist, lo := max(i-j, j-i), min(i, j); {
			case dist == 0:
				v = 3 + float64(i%5)
			case dist == 1:
				v = -1
			case dist == 7 && lo%3 == 0:
				v = -0.5
			default:
				continue
			}
			col = append(col, j)
			val = append(val, v)
		}
		rp = append(rp, len(col))
	}
	for i := range n {
		b = append(b, 1+math.Sin(float64(i)*0.37))
	}
	return
}

func TestSparsePcgMatchesDenseSolverAndRejectsBadInput(t *testing.T) {
	n := 40
	rp, col, val, b := pcgSystem(n)
	dense := make([]float64, n*n)
	for i := range n {
		for k := rp[i]; k < rp[i+1]; k++ {
			dense[i*n+col[k]] = val[k]
		}
	}
	want := append([]float64(nil), b...)
	if err := LdltSolve(dense, want); err != nil {
		t.Fatal(err)
	}
	x, work := make([]float64, n), make([]float64, 4*n)
	stop := PcgStop[float64]{Tol: 1e-13, MaxIter: 200}
	it, err := SparsePcgSolve(rp, col, val, b, x, work, stop)
	if err != nil || it == 0 || it > n+5 {
		t.Fatalf("iterations %d, %v", it, err)
	}
	for i := range x {
		if math.Abs(x[i]-want[i]) > 1e-10 {
			t.Fatalf("x[%d]", i)
		}
	}
	if it, err := SparsePcgSolve(rp, col, val, b, x, work, stop); it != 0 || err != nil {
		t.Fatalf("solved start: %d %v", it, err)
	}
	neg := make([]float64, len(val))
	for i, v := range val {
		neg[i] = -v
	}
	one := PcgStop[float64]{Tol: 1e-30, MaxIter: 1}
	run := func(rp []int, v []float64, w int, st PcgStop[float64]) string {
		_, err := SparsePcgSolve(rp, col, v, b, make([]float64, n), work[:w], st)
		return x33Name(err)
	}
	for _, c := range []struct{ got, want string }{
		{run(rp[1:], val, 4*n, stop), "row_ptr"},
		{run(rp, neg, 4*n, stop), "val"},
		{run(rp, val, 4*n-1, stop), "x"},
		{run(rp, val, 4*n, one), "noconv"},
	} {
		if c.got != c.want {
			t.Fatalf("got %s want %s", c.got, c.want)
		}
	}
}
