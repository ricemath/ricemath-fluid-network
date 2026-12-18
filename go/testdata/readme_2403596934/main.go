package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.DarcyFrictionFactor(200000, 0.0005)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("f=%.6f\n", r)
}
