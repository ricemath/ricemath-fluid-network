package fluidnetwork_test

import (
	"errors"
	"fmt"
	"math"
	"os"

	fluidnetwork "github.com/ricemath/ricemath-fluid-network-rust/go"
)

func ExampleEmitterFlow() {
	// docs:start
	r, err := fluidnetwork.EmitterFlow(0.0, 0.5, -5.0)
	fmt.Printf("err=%v q=%.10g dq=%.10g\n", err, r[0], r[1])
	// docs:end

	// Output:
	// err=<nil> q=0 dq=0
}

func ExampleWorkLen() {
	fmt.Printf("work_len(3, 2) = %d\n", fluidnetwork.WorkLen(3, 2))
	// Output:
	// work_len(3, 2) = 16
}

func ExampleReynolds() {
	re, err := fluidnetwork.Reynolds(0.0, 0.05, 1e-06)
	fmt.Printf("err=%v re=%.10g\n", err, re)
	// Output:
	// err=<nil> re=0
}

func ExampleInpCounts() {
	data, err := os.ReadFile("testdata/fixtures/net_1.inp")
	if err != nil {
		fmt.Println(err)
		return
	}
	c, err := fluidnetwork.InpCounts(string(data))
	fmt.Printf("err=%v junctions=%d reservoirs=%d tanks=%d pipes=%d\n", err, c.Junctions, c.Reservoirs, c.Tanks, c.Pipes)
	// Output:
	// err=<nil> junctions=3 reservoirs=1 tanks=1 pipes=4
}

func Example_errors() {
	// docs:start
	_, err := fluidnetwork.HazenWilliamsLoss(math.NaN(), 1.0, 0.1, 100.0)
	var in *fluidnetwork.InvalidInputError
	fmt.Println(errors.Is(err, fluidnetwork.ErrInvalidInput), errors.As(err, &in))
	fmt.Println(in.Name, "|", err)
	// docs:end

	// Output:
	// true true
	// q | invalid input q: must be finite
}
