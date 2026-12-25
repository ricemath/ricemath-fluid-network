package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.HazenWilliamsLoss(0.05, 100, 0.3, 130)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("loss=%.6f m, slope=%.6f\n", r[0], r[1])
}
