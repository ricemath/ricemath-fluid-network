# fluidnetwork

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-network.svg)](https://pkg.go.dev/ricemath.com/fluid-network)

The package `fluidnetwork` calculates the hydraulics of water pipe networks: friction factors, head loss, demand, pump and tank functions, a linear solver, the global gradient method, extended period runs and an input file reader. It is a port of the Rust crate `ricemath-fluid-network` of the same repository.

## Install

```text
go get ricemath.com/fluid-network@latest
```

Use Go 1.24 or later. The package uses the standard library only. It needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.EmitterFlow(0.0, 0.5, -5.0)
	fmt.Printf("err=%v q=%.10g dq=%.10g\n", err, r[0], r[1])
}
```

```text
err=<nil> q=0 dq=0
```

## Functions

| Name | Use |
|---|---|
| `Reynolds` | Reynolds number |
| `DarcyFrictionFactor` | Darcy friction factor |
| `DarcyWeisbachLoss` | Darcy-Weisbach head loss |
| `ColebrookFrictionFactor` | Colebrook friction factor |
| `ChurchillFrictionFactor` | Churchill friction factor |
| `HaalandFrictionFactor` | Haaland friction factor |
| `EmitterFlow` | Emitter flow and its derivative |
| `PressureDemand` | Pressure-dependent demand |
| `EpsRun` | Extended period run |
| `GgaSolve` | Global gradient method solver |
| `HazenWilliamsLoss` | Hazen-Williams head loss |
| `HazenWilliamsResistance` | Hazen-Williams resistance |
| `InpCounts` | Counts of the items in an input file |
| `InpRead` | Input file reader |
| `FlowUnitFactor` | Flow unit factor |
| `PipeLoss` | Pipe head loss for a chosen law |
| `LdltSolve` | Linear solver |
| `ManningLoss` | Manning head loss |
| `MinorLoss` | Minor loss |
| `WorkLen` | Length of the work buffer |
| `CheckSlices` | Check of slice lengths |
| `PumpCurveOnePoint` | Pump curve from one point |
| `PumpCurveThreePoints` | Pump curve from three points |
| `PumpGain` | Pump head gain |
| `PumpFlowAtHead` | Pump flow at a head |
| `TankArea` | Tank area |
| `TankVolume` | Tank volume |
| `TankStep` | Tank step |
| `PatternFactor` | Pattern factor |
| `CurveTankVolume` | Volume of a tank with a curve |
| `CurveTankLevel` | Level of a tank with a curve |
| `TankFillTime` | Tank fill time |
| `CurveTankFillTime` | Fill time of a tank with a curve |
| `CurveTankStep` | Step of a tank with a curve |

The types are `Float`, `Law`, `Junction`, `FixedHead`, `Pipe`, `Tank`, `Network`, `Options`, `Stats`, `EpsModel`, `EpsBuffers` and `EpsResults`. Functions take `float32` or `float64`.

## Errors

Each function returns an error value as its last result. There are five error types. Test a category with `errors.Is`. Read the fields with `errors.As`.

| Go sentinel | Go type |
|---|---|
| `ErrInvalidInput` | `InvalidInputError` |
| `ErrSingular` | `SingularError` |
| `ErrNoConvergence` | `NoConvergenceError` |
| `ErrNoValue` | `NoValueError` |
| `ErrParse` | `ParseError` |

## Accuracy

The Go functions take the steps of the Rust code. The transcendental functions of Go's `math` are not the `libm` algorithms. Go computes the `float32` ones in `float64`. A Go result can differ from the Rust result in the last bits. The results are not bit-identical to the Rust results.

The Go tests hold every result within the tolerance of each fixture row. These are the same bounds as the Rust tests.

## Versions

Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/fluid-network
- https://github.com/ricemath/ricemath-fluid-network/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](https://github.com/ricemath/ricemath-fluid-network/blob/HEAD/go/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-fluid-network/blob/HEAD/go/LICENSE-APACHE).
