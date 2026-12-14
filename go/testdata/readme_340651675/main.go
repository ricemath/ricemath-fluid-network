package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.ManningLoss(0.05, 100, 0.3, 0.013)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("loss=%.6f slope=%.6f\n", r[0], r[1])
}
