package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.Reynolds(0.05, 0.3, 1e-6)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("re=%.6f\n", r)
}
