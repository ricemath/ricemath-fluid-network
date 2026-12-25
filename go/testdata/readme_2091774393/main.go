package main

import (
	"errors"
	"fmt"
	"math"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	_, err := fluidnetwork.HazenWilliamsLoss(math.NaN(), 1.0, 0.1, 100.0)
	var in *fluidnetwork.InvalidInputError
	fmt.Println(errors.Is(err, fluidnetwork.ErrInvalidInput), errors.As(err, &in))
	fmt.Println(in.Name, "|", err)
}
