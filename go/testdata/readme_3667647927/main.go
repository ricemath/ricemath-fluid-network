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
	work := make([]float64, fluidnetwork.WorkLen(1, 1))
	heads := make([]float64, 1)
	flows := make([]float64, 1)
	if err := fluidnetwork.CheckSlices(&net, work, heads, flows); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println("sizes ok")
}
