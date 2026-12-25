package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	fmt.Printf("work_len=%d\n", fluidnetwork.WorkLen(3, 2))
}
