package fluidnetwork

func replayGga[T Float](a []T) (T, error) {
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
	if d.kind == 0 {
		return h[d.index], nil
	}
	return q[d.index], nil
}
