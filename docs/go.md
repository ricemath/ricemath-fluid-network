# Go library: package `fluidnetwork`

A pure Go port of every public function of the Rust crate `ricemath-fluid-network`. The Go
functions take the steps of the Rust code.

## Status

| Part | Content | State |
|---|---|---|
| 1 | Shared types, errors, float helpers, `HazenWilliamsLoss` | done |
| 2 | Friction factors and Darcy-Weisbach functions | done |
| 3 | Demand, pump and tank functions | done |
| 4 | Linear solver and the global gradient method | done |
| 5 | Input file reader, `ManningLoss`, `MinorLoss` | done |
| 6 | Fixture replays | done |
| 7 | `EpsRun` and the function-map test | done |
| 8 | This document, the checked example, the README line | done |

## Use

- Module path: `ricemath.com/fluid-network`; package `fluidnetwork`.
- Go 1.24 or newer. Standard library only: no `require` line and no `go.sum`.
- Install from the module proxy:

```text
go get ricemath.com/fluid-network@latest
```

- See [go/README.md](../go/README.md) for the install steps, the example and the version rules.

## API

`float32` and `float64` work through the type set `Float` (`~float32 | ~float64`). Head and
head loss are in m of water, flow is in m^3/s, length and diameter are in m, tank level is in m.
Public types have no package name in them. A function that gives a
value and its derivative returns `[2]T`.

| Rust | Go |
|---|---|
| `reynolds` | `Reynolds` |
| `darcy_friction_factor` | `DarcyFrictionFactor` |
| `darcy_weisbach_loss` | `DarcyWeisbachLoss` |
| `colebrook_friction_factor` | `ColebrookFrictionFactor` |
| `churchill_friction_factor` | `ChurchillFrictionFactor` |
| `haaland_friction_factor` | `HaalandFrictionFactor` |
| `emitter_flow` | `EmitterFlow` |
| `pressure_demand` | `PressureDemand` |
| `eps_run` | `EpsRun` |
| `gga_solve` | `GgaSolve` |
| `hazen_williams_loss` | `HazenWilliamsLoss` |
| `hazen_williams_resistance` | `HazenWilliamsResistance` |
| `inp_counts` | `InpCounts` |
| `inp_read` | `InpRead` |
| `flow_unit_factor` | `FlowUnitFactor` |
| `pipe_loss` | `PipeLoss` |
| `ldlt_solve` | `LdltSolve` |
| `manning_loss` | `ManningLoss` |
| `minor_loss` | `MinorLoss` |
| `work_len` | `WorkLen` |
| `check_slices` | `CheckSlices` |
| `pump_curve_one_point` | `PumpCurveOnePoint` |
| `pump_curve_three_points` | `PumpCurveThreePoints` |
| `pump_gain` | `PumpGain` |
| `pump_flow_at_head` | `PumpFlowAtHead` |
| `tank_area` | `TankArea` |
| `tank_volume` | `TankVolume` |
| `tank_step` | `TankStep` |
| `pattern_factor` | `PatternFactor` |
| `curve_tank_volume` | `CurveTankVolume` |
| `curve_tank_level` | `CurveTankLevel` |
| `tank_fill_time` | `TankFillTime` |
| `curve_tank_fill_time` | `CurveTankFillTime` |
| `curve_tank_step` | `CurveTankStep` |

| Rust type | Go type |
|---|---|
| `Error` | the 5 error types of the section Errors |
| `Law` | `Law` (with `HazenWilliams`, `DarcyWeisbach`, `ChezyManning`) |
| `Junction`, `FixedHead`, `Pipe`, `Tank`, `Network` | `Junction`, `FixedHead`, `Pipe`, `Tank`, `Network` |
| `Options`, `Stats` | `Options`, `Stats` |
| `EpsModel`, `EpsBuffers`, `EpsResults` | `EpsModel`, `EpsBuffers`, `EpsResults` |

## Errors

| Rust variant | Go sentinel | Go type | Text (as the Rust `Display`) |
|---|---|---|---|
| `InvalidInput` | `ErrInvalidInput` | `InvalidInputError` | `invalid input <name>: <reason>` |
| `Singular` | `ErrSingular` | `SingularError` | `singular: junction <n> has no path to a fixed-head node` |
| `NoConvergence` | `ErrNoConvergence` | `NoConvergenceError` | `no convergence after <n> iterations` |
| `NoValue` | `ErrNoValue` | `NoValueError` | `no value: <reason>` |
| `Parse` | `ErrParse` | `ParseError` | `parse error at line <n>: <reason>` |

Test a category with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Read the fields with
`errors.As(err, &target)`, where `target` is a pointer to the error type.

## Results and bits

The Go functions take the steps of the Rust code, but the transcendental functions of Go's `math`
are not the `libm` algorithms, and Go computes the `float32` ones in `float64`. A Go result can
differ from the Rust result in the last bits. The results are not bit-identical to the Rust results.

The Go tests hold every result within the tolerance of each fixture row, the same bounds as the
Rust tests. A product that feeds a sum is written `T(x*y) + z`, so that no architecture fuses it into
an FMA.

## Tests

The Go tests replay the fixture files `tests/fixtures/values.tsv` and `tests/fixtures/values_f32.tsv`.
The Go steps of `tools/gate.sh` run these commands in `go/`:

- `gofumpt -l .` and `goimports -l .` (print nothing)
- `go vet ./...`
- `staticcheck ./...`
- `golangci-lint run ./...` (configuration `go/.golangci.yml`)
- `go test -race ./...`
- cross builds with `go build ./...` for linux/arm64, darwin/arm64, windows/amd64, js/wasm and
  big-endian linux/s390x

## Example

The code of these parts is in `go/example_test.go`. The Go test `TestDocsGoHoldsTheExample` keeps
the code and the output equal to this document.

```go
r, err := fluidnetwork.EmitterFlow(0.0, 0.5, -5.0)
fmt.Printf("err=%v q=%.10g dq=%.10g\n", err, r[0], r[1])
```

```go
_, err := fluidnetwork.HazenWilliamsLoss(math.NaN(), 1.0, 0.1, 100.0)
var in *fluidnetwork.InvalidInputError
fmt.Println(errors.Is(err, fluidnetwork.ErrInvalidInput), errors.As(err, &in))
fmt.Println(in.Name, "|", err)
```

<!-- expected output of go/example_test.go -->

```text
err=<nil> q=0 dq=0
true true
q | invalid input q: must be finite
```

## Uncertainty

Each function that has an uncertainty form in the C header has a form with a `U` suffix and a form
with a `Propagate` suffix: `BulkDecay`, `ChurchillFrictionFactor`, `ColebrookFrictionFactor`, `DarcyFrictionFactor`, `DarcyWeisbachLoss`, `DarcyWeisbachLossCw`, `EmitterFlow`, `HaalandFrictionFactor`, `HazenWilliamsLoss`, `HazenWilliamsLossRhw`, `HazenWilliamsResistance`, `ManningLoss`, `MinorLoss`, `PipeStepOutletLag`, `PipeTravelTime`, `PressureDemand`, `PumpCurveOnePoint`, `PumpFlowAtHead`, `PumpGain`, `Reynolds`, `TankCmixStep`, `WallRateFirstOrder`. The `U` form takes a `Measured` (a value and its standard
deviation) for each input. The `Propagate` form takes slices and an optional correlation matrix,
and also gives the gradient. The plain calls do not change: their signatures, results and speed
are the same as before, and they do not call the code of the `U` forms. `PumpGain` and
`PumpFlowAtHead` take the curve as three `Measured` values, then the speed and the flow or head;
their `Propagate` slices are in the order curve entry 0, 1, 2, speed, flow or head.

The two calls below have the same inputs. The first is the plain call; the second is the `U` call
with a standard deviation of 0 for each input. The value of the second has the same bits as the
plain result, and its standard deviation is 0.

```go
plain, _ := fluidnetwork.MinorLoss(0.05, 0.3, 1.5)
u, _ := fluidnetwork.MinorLossU(
	fluidnetwork.ExactMeasured(0.05), fluidnetwork.ExactMeasured(0.3), fluidnetwork.ExactMeasured(1.5))
fmt.Println(plain[0] == u[0].Value, u[0].StdDev)
```

A pump example, with a plain call and a call with an uncertain flow (test numbers). The value of the
second call has the bits of the first; its standard deviation comes from the flow.

```go
plain, _ := fluidnetwork.PumpGain([3]float64{4, 1, 2}, 1, 1)
flow, _ := fluidnetwork.NewMeasured(1.0, 0.01)
curve := [3]fluidnetwork.Measured[float64]{
	fluidnetwork.ExactMeasured(4.0), fluidnetwork.ExactMeasured(1.0), fluidnetwork.ExactMeasured(2.0)}
u, _ := fluidnetwork.PumpGainU(curve, fluidnetwork.ExactMeasured(1.0), flow)
fmt.Println(plain[0] == u[0].Value, u[0].StdDev > 0)
```

An output that has no standard deviation (for example the slope at a flow of 0) has a reason in
`Err` and NaN in `Value` and `StdDev`. The Rust functions of the same names give the same errors,
warnings and unavailable outputs. The table `tests/data/uncertain_reference.tsv` is replayed by
`go/uncertain_reference_test.go`; the module keeps a byte-identical copy in `go/testdata/data/`.

## Forms with uncertainty that are not in this language yet

| Function | Reason |
| --- | --- |
| `tank_area_u` | Not exported; the Go form comes with its own task. |
| `pump_curve_three_points_u` | Not exported; the Go form comes with its own task. |
| `node_mix_u` | Not exported; the Go form comes with its own task. |
