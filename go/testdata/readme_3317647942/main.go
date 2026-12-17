package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.PressureDemand(0.01, 0, 20, 10, 0.5)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("demand=%.6f slope=%.6f\n", r[0], r[1])
}
