package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.EmitterFlow(0.5, 0.5, 20)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("flow=%.6f slope=%.6f\n", r[0], r[1])
}
