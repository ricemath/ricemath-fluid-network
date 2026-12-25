package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.PumpGain([3]float64{40, 25000, 2}, 1, 0.02)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("gain=%.6f slope=%.6f\n", r[0], r[1])
}
