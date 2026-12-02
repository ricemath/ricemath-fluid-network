package fluidnetwork

func replayGga[T Float](a []T) (T, error) {
	d := network(a)
	g := groups(a, 5, ints(a[2], a[3], a[4]), []int{2, 1, 7})
	n := Network[T]{
		Junctions: chunks(g[0], 2, func(v []T) Junction[T] { return Junction[T]{v[0], v[1]} }),
		Fixed:     chunks(g[1], 1, func(v []T) FixedHead[T] { return FixedHead[T]{v[0]} }),
		Pipes: chunks(g[2], 7, func(v []T) Pipe[T] {
			return Pipe[T]{intOf(v[0]), intOf(v[1]), v[2], v[3], v[4], v[5], intOf(v[6]) != 0}
		}),
	}
	h, q := make([]T, len(n.Junctions)), make([]T, len(n.Pipes))
	o := OptionsStandard[T]()
	_, e := GgaSolve(&n, func(k int, x T) ([2]T, error) {
		p := n.Pipes[k]
		v, e := HazenWilliamsLoss(x, p.Length, p.Diameter, p.Roughness)
		u := x / area(p.Diameter)
		v[0] += p.MinorLoss * T(u*abs(u)) / (2 * T(gravity))
		v[1] += p.MinorLoss * abs(u) / (T(gravity) * area(p.Diameter))
		return v, e
	}, &o, make([]T, WorkLen(len(h), len(q))), h, q)
	if e != nil {
		return 0, e
	}
	if intOf(a[0]) == 0 {
		return h[intOf(a[1])], nil
	}
	return q[intOf(a[1])], nil
}
