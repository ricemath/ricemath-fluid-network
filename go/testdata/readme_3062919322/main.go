package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	text := "[JUNCTIONS]\nJ1 10 0.5\n\n[RESERVOIRS]\nR1 50\n\n[PIPES]\nP1 R1 J1 100 300 130 0 Open\n\n[OPTIONS]\nUnits LPS\n"
	tables := fluidnetwork.InpTables[float64]{
		JunctionIDs: make([]string, 1), ReservoirIDs: make([]string, 1), PipeIDs: make([]string, 1),
		Junctions: make([]fluidnetwork.Junction[float64], 1), Reservoirs: make([]fluidnetwork.FixedHead[float64], 1),
		Pipes: make([]fluidnetwork.Pipe[float64], 1),
	}
	opts, err := fluidnetwork.InpRead(text, &tables)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("units=%d ids=%s %s %s\n", opts.Units, tables.JunctionIDs[0], tables.ReservoirIDs[0], tables.PipeIDs[0])
	fmt.Printf("demand=%.6f head=%.6f length=%.6f\n", tables.Junctions[0].Demand, tables.Reservoirs[0].Head, tables.Pipes[0].Length)
}
