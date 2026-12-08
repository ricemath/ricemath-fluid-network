// Package fluidnetwork provides hydraulics of water pipe networks, porting the
// Rust crate ricemath-fluid-network in this repository. Units are SI: lengths
// and heads in m, flows in m^3/s, and times in s. The input reader preserves
// the values and units of its input file.
package fluidnetwork

// Version is the version of the corresponding Rust crate.
const Version = "0.1.1"

// Float is the floating-point type used by hydraulic calculations.
type Float interface{ ~float32 | ~float64 }
