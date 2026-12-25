package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	model := fluidnetwork.EpsModel[float64]{
		Junctions:  []fluidnetwork.Junction[float64]{{Elevation: 0, Demand: 0.01}},
		Reservoirs: []fluidnetwork.FixedHead[float64]{{Head: 50}},
		Tanks:      []fluidnetwork.Tank[float64]{{Elevation: 20, InitLevel: 2, MinLevel: 0.5, MaxLevel: 5, Diameter: 6}},
		Pipes: []fluidnetwork.Pipe[float64]{
			{Start: 1, End: 0, Length: 100, Diameter: 0.3, Roughness: 130, Open: true},
			{Start: 0, End: 2, Length: 100, Diameter: 0.3, Roughness: 130, Open: true},
		},
		Law: fluidnetwork.HazenWilliams[float64](), Pattern: []float64{1, 1.5}, PatternStep: 3600, HydraulicStep: 3600, Steps: 2,
	}
	options := fluidnetwork.Options[float64]{Tolerance: 1e-8, MaxIterations: 50}
	buffers := fluidnetwork.EpsBuffers[float64]{
		Work:      make([]float64, fluidnetwork.WorkLen(1, 2)),
		Junctions: make([]fluidnetwork.Junction[float64], 1),
		Fixed:     make([]fluidnetwork.FixedHead[float64], 2),
	}
	results := fluidnetwork.EpsResults[float64]{Heads: make([]float64, 2), Flows: make([]float64, 4), Levels: make([]float64, 3)}
	if err := fluidnetwork.EpsRun(&model, &options, buffers, results); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("heads=%.6f %.6f\n", results.Heads[0], results.Heads[1])
	fmt.Printf("levels=%.6f %.6f %.6f\n", results.Levels[0], results.Levels[1], results.Levels[2])
}
