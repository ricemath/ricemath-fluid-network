package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	text := "[JUNCTIONS]\nJ1 10 0.5\n\n[RESERVOIRS]\nR1 50\n\n[PIPES]\nP1 R1 J1 100 300 130 0 Open\n\n[OPTIONS]\nUnits LPS\n"
	c, err := fluidnetwork.InpCounts(text)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("junctions=%d reservoirs=%d tanks=%d pipes=%d\n", c.Junctions, c.Reservoirs, c.Tanks, c.Pipes)
}
