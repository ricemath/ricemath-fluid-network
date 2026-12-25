package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	pipe := fluidnetwork.Pipe[float64]{Start: 1, End: 0, Length: 100, Diameter: 0.3, Roughness: 130, Open: true}
	net := fluidnetwork.Network[float64]{
		Junctions: []fluidnetwork.Junction[float64]{{Elevation: 0, Demand: 0.01}},
		Fixed:     []fluidnetwork.FixedHead[float64]{{Head: 50}},
		Pipes:     []fluidnetwork.Pipe[float64]{pipe},
	}
	law := fluidnetwork.HazenWilliams[float64]()
	loss := func(i int, q float64) ([2]float64, error) {
		return fluidnetwork.PipeLoss(law, &net.Pipes[i], q)
	}
	options := fluidnetwork.Options[float64]{Tolerance: 1e-8, MaxIterations: 50}
	work := make([]float64, fluidnetwork.WorkLen(1, 1))
	heads := make([]float64, 1)
	flows := make([]float64, 1)
	stats, err := fluidnetwork.GgaSolve(&net, loss, &options, work, heads, flows)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("head=%.6f flow=%.6f rounds=%d\n", heads[0], flows[0], stats.Iterations)
}
