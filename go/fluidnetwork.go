package fluidnetwork

// Version is the version of the corresponding Rust crate.
const Version = "0.1.1"

// Float is the floating-point type used by hydraulic calculations.
type Float interface{ ~float32 | ~float64 }
