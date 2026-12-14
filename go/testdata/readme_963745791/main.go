package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	fmt.Printf("factor=%.6f\n", fluidnetwork.FlowUnitFactor[float64](fluidnetwork.LPS))
}
