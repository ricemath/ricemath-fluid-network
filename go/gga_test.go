package fluidnetwork

import (
	"errors"
	"math"
	"testing"
)

func decodedNetwork[T Float](a []T) Network[T] {
	d := network(a)
	n := Network[T]{}
	for _, j := range d.junctions {
		n.Junctions = append(n.Junctions, Junction[T]{j.elevation, j.demand})
	}
	for _, f := range d.fixed {
		n.Fixed = append(n.Fixed, FixedHead[T]{f})
	}
	for _, p := range d.pipes {
		n.Pipes = append(n.Pipes, Pipe[T]{p.start, p.end, p.length, p.diameter, p.roughness, p.minorLoss, p.open})
	}
	return n
}

func networkLoss[T Float](p Pipe[T], q T) ([2]T, error) {
	v, err := HazenWilliamsLoss(q, p.Length, p.Diameter, p.Roughness)
	if err != nil {
		return v, err
	}
	if p.MinorLoss > 0 {
		a := area(p.Diameter)
		u := q / a
		v[0] += p.MinorLoss * T(u*abs(u)) / (2 * T(gravity))
		v[1] += p.MinorLoss * abs(u) / (T(gravity) * a)
	}
	return v, nil
}

func runNetwork[T Float](n *Network[T]) ([]T, []T, Stats[T], error) {
	h, q := make([]T, len(n.Junctions)), make([]T, len(n.Pipes))
	w := make([]T, WorkLen(len(h), len(q)))
	o := OptionsStandard[T]()
	s, e := GgaSolve(n, func(k int, x T) ([2]T, error) { return networkLoss(n.Pipes[k], x) }, &o, w, h, q)
	return h, q, s, e
}

func ggaReplay[T Float](t *testing.T) {
	t.Helper()
	c := counts(replay(t, "gga_solve", func(a []T) (T, error) {
		n := decodedNetwork(a)
		h, q, _, e := runNetwork(&n)
		if e != nil {
			return 0, e
		}
		if intOf(a[0]) == 0 {
			return h[intOf(a[1])], nil
		}
		return q[intOf(a[1])], nil
	}))
	want := [3]int{59, 4, 26}
	if is32[T]() {
		want[2] = 12
	}
	if c != want {
		t.Fatal(c)
	}
}
func TestGgaSolveReplays(t *testing.T) { ggaReplay[float64](t); ggaReplay[float32](t) }

func TestGgaSolveConservesFlowAndHead(t *testing.T) {
	for _, r := range rows[float64]() {
		if r.function != "gga_solve" || r.errText != "" {
			continue
		}
		n := decodedNetwork(r.args)
		h, q, _, e := runNetwork(&n)
		if e != nil {
			t.Fatal(e)
		}
		qs, hs := minPositive[float64](), minPositive[float64]()
		for _, v := range q {
			qs = max(qs, abs(v))
		}
		for _, v := range h {
			hs = max(hs, abs(v))
		}
		for _, v := range n.Fixed {
			hs = max(hs, abs(v.Head))
		}
		for j, node := range n.Junctions {
			balance := -node.Demand
			for k, p := range n.Pipes {
				if p.End == j {
					balance += q[k]
				}
				if p.Start == j {
					balance -= q[k]
				}
			}
			if abs(balance) > 1e-9*qs {
				t.Fatal(r.group, j, balance)
			}
		}
		for k, p := range n.Pipes {
			if !p.Open {
				if q[k] != 0 {
					t.Fatal("closed pipe", k, q[k])
				}
				continue
			}
			v := val(networkLoss(p, q[k]))
			if abs(v[0]-(nodeHead(&n, h, p.Start)-nodeHead(&n, h, p.End))) > 1e-9*hs {
				t.Fatal(r.group, k, v, q)
			}
		}
	}
}

func TestGgaSolveTreeAndErrors(t *testing.T) {
	pipe := func(s, e int) Pipe[float64] { return Pipe[float64]{s, e, 80, 0.25, 115, 0, true} }
	n := Network[float64]{[]Junction[float64]{{0, 0.01}, {0, 0.01}, {0, 0.01}}, []FixedHead[float64]{{0}}, []Pipe[float64]{pipe(3, 0), pipe(0, 1), pipe(1, 2)}}
	_, q, s, e := runNetwork(&n)
	if e != nil || s.Iterations < 2 || s.Change > OptionsStandard[float64]().Tolerance {
		t.Fatal(s, e)
	}
	for k, want := range []float64{0.03, 0.02, 0.01} {
		if abs(q[k]-want) > 8*ulp(want) {
			t.Fatal(q)
		}
	}
	n.Junctions = n.Junctions[:1]
	n.Pipes = []Pipe[float64]{pipe(1, 0)}
	o := OptionsStandard[float64]()
	w := make([]float64, 4)
	law := func(k int, x float64) ([2]float64, error) { return networkLoss(n.Pipes[k], x) }
	for _, c := range []struct {
		nw, nh, nq int
		name       string
	}{{3, 1, 1, "work"}, {4, 0, 1, "heads"}, {4, 1, 0, "flows"}, {4, 2, 1, "heads"}, {4, 1, 2, "flows"}} {
		_, e := GgaSolve(&n, law, &o, w[:c.nw], make([]float64, c.nh), make([]float64, c.nq))
		if invalidName(e) != c.name {
			t.Fatal(c, e)
		}
	}
	once := o
	once.MaxIterations = 1
	_, e = GgaSolve(&n, law, &once, w, make([]float64, 1), make([]float64, 1))
	var nc *NoConvergenceError
	if !errors.As(e, &nc) || nc.Iterations != 1 {
		t.Fatal(e)
	}
	bad := &ParseError{7, "test closure"}
	for _, c := range []struct {
		v       [2]float64
		e, want error
	}{{[2]float64{math.Inf(1), 1}, nil, ErrNoValue}, {[2]float64{}, bad, bad}} {
		_, e := GgaSolve(&n, func(int, float64) ([2]float64, error) { return c.v, c.e }, &o, w, make([]float64, 1), make([]float64, 1))
		if !errors.Is(e, c.want) {
			t.Fatal(e)
		}
	}
	n.Pipes[0].Open = false
	_, e = GgaSolve(&n, func(int, float64) ([2]float64, error) { t.Fatal("closed pipe loss called"); return [2]float64{}, bad }, &o, w, make([]float64, 1), make([]float64, 1))
	var singular *SingularError
	if !errors.As(e, &singular) || singular.Junction != 0 {
		t.Fatal(e)
	}
}
