package fluidnetwork

import "math"

func nodeHead[T Float](net *Network[T], heads []T, node int) T {
	if node < len(heads) {
		return heads[node]
	}
	return net.Fixed[node-len(heads)].Head
}

func assembleGga[T Float](net *Network[T], a, f, p, y, q []T) {
	n := len(f)
	clear(a)
	for j, node := range net.Junctions {
		f[j] = -node.Demand
	}
	for k, pipe := range net.Pipes {
		if !pipe.Open {
			continue
		}
		ends := [2]int{pipe.Start, pipe.End}
		for side, s := range ends {
			if s >= n {
				continue
			}
			e := ends[1-side]
			a[s*n+s] += p[k]
			f[s] -= T(1-2*side) * T(q[k]-y[k])
			if e < n {
				a[s*n+e] -= p[k]
			} else {
				f[s] += T(p[k] * nodeHead(net, f, e))
			}
		}
	}
}

func minPositive[T Float]() T {
	v := math.Ldexp(1, -1022)
	if is32[T]() {
		v = math.Ldexp(1, -126)
	}
	return T(v)
}

func ggaSlopes[T Float](net *Network[T], loss func(int, T) ([2]T, error), q, p, y []T) error {
	largest := T(0)
	for k, pipe := range net.Pipes {
		if !pipe.Open {
			continue
		}
		v, err := loss(k, q[k])
		if err != nil {
			return err
		}
		v, err = values(v)
		if err != nil {
			return err
		}
		p[k], y[k] = v[1], v[0]
		largest = max(largest, v[1])
	}
	floor := max(T(largest*sqrt(epsilon[T]())), minPositive[T]())
	for k, pipe := range net.Pipes {
		if pipe.Open {
			p[k] = 1 / max(p[k], floor)
			y[k] = p[k] * y[k]
		}
	}
	return nil
}

func updateGga[T Float](net *Network[T], f, p, y, q []T) (T, error) {
	dsum, qsum := T(0), T(0)
	for k, pipe := range net.Pipes {
		if !pipe.Open {
			continue
		}
		qn, err := scalarValue(T(q[k]-y[k]) + T(p[k]*T(nodeHead(net, f, pipe.Start)-nodeHead(net, f, pipe.End))))
		if err != nil {
			return 0, err
		}
		dsum += abs(qn - q[k])
		qsum += abs(qn)
		q[k] = qn
	}
	return scalarValue(dsum / max(qsum, minPositive[T]()))
}

// GgaSolve solves h(q) = H_start-H_end and junction continuity through A H = F, using caller work slices; SI heads in m, flows in m^3/s, loss returns [h, dh/dq].
// Non-nil net/options required. Open pipes start at 1 m/s, closed at zero; convergence requires two successive changes within tolerance.
// Errors: InvalidInputError (network, options, work, heads, flows, in order), loss callback errors, SingularError (pivot), NoValueError (nonfinite), NoConvergenceError (iteration limit).
func GgaSolve[T Float](net *Network[T], loss func(int, T) ([2]T, error), options *Options[T], work, heads, flows []T) (Stats[T], error) {
	if err := firstError(net.Check(), options.Check(), CheckSlices(net, work, heads, flows)); err != nil {
		return Stats[T]{}, err
	}
	n, np := len(heads), len(flows)
	a, rest := work[:n*n], work[n*n:]
	f, rest := rest[:n], rest[n:]
	p, y := rest[:np], rest[np:2*np]
	for k, pipe := range net.Pipes {
		flows[k] = 0
		if pipe.Open {
			flows[k] = area(pipe.Diameter)
		}
		if _, err := scalarValue(flows[k]); err != nil {
			return Stats[T]{}, err
		}
	}
	last := T(math.Inf(1))
	for it := 1; it <= options.MaxIterations; it++ {
		if err := ggaSlopes(net, loss, flows, p, y); err != nil {
			return Stats[T]{}, err
		}
		assembleGga(net, a, f, p, y, flows)
		if err := LdltSolve(a, f); err != nil {
			return Stats[T]{}, err
		}
		for _, h := range f {
			if _, err := scalarValue(h); err != nil {
				return Stats[T]{}, err
			}
		}
		change, err := updateGga(net, f, p, y, flows)
		if err != nil {
			return Stats[T]{}, err
		}
		if change <= options.Tolerance && last <= options.Tolerance {
			copy(heads, f)
			return Stats[T]{it, change}, nil
		}
		last = change
	}
	return Stats[T]{}, &NoConvergenceError{options.MaxIterations}
}
