package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.HazenWilliamsResistance(100, 0.3, 130)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("resistance=%.6f\n", r)
}
