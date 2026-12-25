package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.PumpCurveOnePoint(0.02, 30)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("h0=%.6f r=%.6f c=%.6f\n", r[0], r[1], r[2])
}
