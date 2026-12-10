// Package fluidnetwork calculates the hydraulics of water pipe networks.
//
// It is a port of the Rust crate ricemath-fluid-network of the same
// repository. The package is pure Go and uses the standard library only. It
// needs no cgo and no other module.
//
// Units are SI: lengths and heads in m, flows in m^3/s, and times in s. The
// input file reader keeps the values and units of its input file.
//
// # Functions
//
// The package holds friction factors and head loss ([HazenWilliamsLoss],
// [DarcyWeisbachLoss], [ManningLoss], [MinorLoss]), demand functions
// ([EmitterFlow], [PressureDemand]), pump and tank functions ([PumpGain],
// [TankStep]), the linear solver [LdltSolve], the global gradient method
// [GgaSolve], the extended period run [EpsRun] and the input file reader
// [InpRead].
//
// # Types
//
// The type set [Float] is ~float32 | ~float64. Functions take either type. A
// function that gives a value and its derivative returns [2]T. The network is
// described with [Junction], [FixedHead], [Pipe], [Tank], [Network] and
// [Options].
//
// # Errors
//
// Each function returns an error value as its last result. There are five
// error types: [InvalidInputError], [SingularError], [NoConvergenceError],
// [NoValueError] and [ParseError]. Test a category with errors.Is and one of
// [ErrInvalidInput], [ErrSingular], [ErrNoConvergence], [ErrNoValue] and
// [ErrParse]. Read the fields with errors.As.
//
// # Examples
//
// The examples in the file example_test.go show how to call the package.
// They appear in the documentation of the functions.
package fluidnetwork
