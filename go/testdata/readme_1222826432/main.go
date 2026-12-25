package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.PatternFactor([]float64{0.8, 1.2, 1}, 3600, 5000)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("factor=%.6f\n", r)
}
