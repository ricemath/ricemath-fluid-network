package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	tank := fluidnetwork.Tank[float64]{Elevation: 10, InitLevel: 2, MinLevel: 0.5, MaxLevel: 5, Diameter: 6}
	r, err := fluidnetwork.TankArea(&tank)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%.6f\n", r)
}
