package fluidnetwork

import "testing"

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
