package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	pipe := fluidnetwork.Pipe[float64]{Start: 1, End: 0, Length: 100, Diameter: 0.3, Roughness: 130, Open: true}
	law := fluidnetwork.HazenWilliams[float64]()
	r, err := fluidnetwork.PipeLoss(law, &pipe, 0.05)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("loss=%.6f slope=%.6f\n", r[0], r[1])
}
