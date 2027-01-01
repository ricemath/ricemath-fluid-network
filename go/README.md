# fluidnetwork, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. Engineers use it to check a pipe plan before they build it. Developers use it to put these calculations in their own programs. For example, you give it a pipe that is 100 m long and 0.2 m wide, and a flow of 0.05 m^3/s. It tells you how much pressure the water loses in that pipe.

## Install

Install the Go package `fluidnetwork` with `go get ricemath.com/fluid-network@v0.1.2`. To build it from a checkout of the repository instead:

```text
git clone https://github.com/ricemath/ricemath-fluid-network
cd ricemath-fluid-network/go
go test ./...
```

To use the package in your own program, make a module and point it to your checkout:

```text
go mod init example.com/demo
go mod edit -require=ricemath.com/fluid-network@v0.0.0 -replace=ricemath.com/fluid-network=../ricemath-fluid-network/go
```

- **Go version:** Go 1.24 or later.
- **Platforms:** every platform that Go supports. The package is pure Go. It needs no cgo and no other module.
- **Import line:**

```go
import fluidnetwork "ricemath.com/fluid-network"
```

## Quick start

A program that gets a result. The head loss is in m and its slope is in m per (m^3/s).

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.HazenWilliamsLoss(0.05, 100, 0.3, 130)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("loss=%.6f m, slope=%.6f\n", r[0], r[1])
}
```

```text
loss=0.178206 m, slope=6.600220
```

A program that shows an error. A flow that is not a number gives an `InvalidInputError`:

```go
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
```

```text
true true
q | invalid input q: must be finite
```

## Functions

Each function takes `float32` or `float64`. The units are SI: lengths and heads in m, flows in m^3/s and times in s.

Words to know:

- **Head:** the energy of the water, written as a height of water in m.
- **Head loss:** the head that the water loses by friction in a pipe or a fitting.
- **Pressure head:** the water pressure, written as a height of water in m.
- **Flow:** the volume of water that passes a point each second, in m^3/s.
- **Junction:** a point where pipes meet and where water can leave the network.
- **Fixed-head node:** a point with a known head, such as a lake or a big tank.
- **Demand:** the flow that leaves the network at a junction.
- **Roughness:** how rough the wall of a pipe is. A rough wall gives more friction.
- **Reynolds number:** a number with no unit. It tells if the flow is smooth or turbulent.
- **Turbulent:** a flow that swirls and mixes. It is not a smooth flow.
- **Viscosity:** how thick a liquid is. Honey has a high viscosity.
- **Minor loss:** the head loss in a bend, a valve or another fitting.
- **Pump curve:** the head that a pump adds at each flow.
- **Pattern:** a list of numbers that repeats and scales the demand over time.
- **Slope:** how fast a result changes when the input changes. Solvers use it to improve their guess.

| Name | What it gives |
|---|---|
| [`HazenWilliamsResistance`](#hazenwilliamsresistance) | Gives one number that describes how much a pipe resists the flow. |
| [`HazenWilliamsLoss`](#hazenwilliamsloss) | Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. |
| [`Reynolds`](#reynolds) | Tells you if the flow in a full pipe is smooth or turbulent. |
| [`DarcyFrictionFactor`](#darcyfrictionfactor) | Tells you how much the pipe wall resists the flow. |
| [`DarcyWeisbachLoss`](#darcyweisbachloss) | Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. |
| [`ManningLoss`](#manningloss) | Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall. |
| [`MinorLoss`](#minorloss) | Tells you how much head the water loses in a fitting, such as a bend or a valve. |
| [`PipeLoss`](#pipeloss) | Tells you the total head loss of one pipe, with its fittings, by the law that you choose. |
| [`PumpCurveOnePoint`](#pumpcurveonepoint) | Builds a pump curve from one design point. |
| [`PumpCurveThreePoints`](#pumpcurvethreepoints) | Builds a pump curve from three measured points. |
| [`PumpGain`](#pumpgain) | Tells you how much head a pump adds at a given flow and speed. |
| [`EmitterFlow`](#emitterflow) | Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. |
| [`PressureDemand`](#pressuredemand) | Tells you how much water a node can give when the pressure is low. |
| [`TankArea`](#tankarea) | Tells you the floor area of a round tank. |
| [`TankVolume`](#tankvolume) | Tells you how much water a round tank holds at a given level. |
| [`TankStep`](#tankstep) | Tells you the new water level of a tank after some time at a given inflow. |
| [`PatternFactor`](#patternfactor) | Tells you the demand multiplier for a time, from a pattern that repeats. |
| [`GgaSolve`](#ggasolve) | Finds the head at each junction and the flow in each pipe of a network, for one moment in time. |
| [`EpsRun`](#epsrun) | Runs a network through time and gives the heads, flows and tank levels at each step. |
| [`InpCounts`](#inpcounts) | Counts the nodes and pipes in the text of a network file. |
| [`InpRead`](#inpread) | Reads a network from the text of a network file into your buffers. |
| [`FlowUnitFactor`](#flowunitfactor) | Gives the number that turns a flow in a file unit into m^3/s. |
| [`WorkLen`](#worklen) | Tells you how many values the work buffer of a network solve must hold. |
| [`CheckSlices`](#checkslices) | Checks that your buffers have the right sizes for a network solve. |

The package has more functions. Their names are not in the list above:

| Name | Call | What it gives |
|---|---|---|
| `ColebrookFrictionFactor` | `ColebrookFrictionFactor[T Float](re, relRoughness T) ([2]T, error)` | Friction factor and its slope, by the Colebrook equation. |
| `ChurchillFrictionFactor` | `ChurchillFrictionFactor[T Float](re, relRoughness T) (T, error)` | Friction factor for any flow, by the Churchill formula. |
| `HaalandFrictionFactor` | `HaalandFrictionFactor[T Float](re, relRoughness T) (T, error)` | Friction factor by the Haaland formula, an explicit estimate. |
| `LdltSolve` | `LdltSolve[T Float](a, b []T) error` | Solves a linear system with a symmetric matrix, in place. |
| `PumpFlowAtHead` | `PumpFlowAtHead[T Float](curve [3]T, speed, head T) ([2]T, error)` | Flow of a pump at a given head, with its slope. |
| `CurveTankVolume` | `CurveTankVolume[T Float](curve [][2]T, level T) (T, error)` | Volume of a tank that has a level-volume curve. |
| `CurveTankLevel` | `CurveTankLevel[T Float](curve [][2]T, volume T) (T, error)` | Level of a tank that has a level-volume curve. |
| `TankFillTime` | `TankFillTime[T Float](tank *Tank[T], level, inflow T) (T, error)` | Time until a tank reaches its limit. |
| `CurveTankFillTime` | `CurveTankFillTime[T Float](curve [][2]T, level, inflow T) (T, error)` | Time until a tank with a curve reaches its limit. |
| `CurveTankStep` | `CurveTankStep[T Float](curve [][2]T, level, inflow, dt T) (T, error)` | Next level of a tank with a curve. |

The types are `Float`, `Law`, `Junction`, `FixedHead`, `Pipe`, `Tank`, `Network`, `Options`, `Stats`, `EpsModel`, `EpsBuffers`, `EpsResults`, `InpTables`, `InpOptions`, `Counts` and `FlowUnits`.

### `HazenWilliamsResistance`

- **In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

- **Call:** `HazenWilliamsResistance[T Float](length, diameter, c T) (T, error)`. For single precision, pass `float32` values, or write `HazenWilliamsResistance[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | m | pipe length in m | Finite and more than 0. |
| `diameter` | `T` | m | inside diameter in m | Finite and more than 0. |
| `c` | `T` | none | Hazen-Williams roughness number, no unit | Finite and more than 0. |

- **Result:** type `T`. The resistance `r`, so that the loss is `r` times the flow to a power.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: `length`, `diameter` or `c` is not finite or is not more than 0. It also fails when the result is too large for the number type (this can happen in `f32` for a very small pipe). To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** One formula with the Hazen-Williams constant and the pipe size.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.HazenWilliamsResistance(100, 0.3, 130)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("resistance=%.6f\n", r)
}
```

```text
resistance=45.733768
```

### `HazenWilliamsLoss`

- **In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

- **Call:** `HazenWilliamsLoss[T Float](q, length, diameter, c T) ([2]T, error)`. For single precision, pass `float32` values, or write `HazenWilliamsLoss[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` | m^3/s | flow in m^3/s | Finite. A negative value means the water flows the other way. |
| `length` | `T` | m | pipe length in m | Finite and more than 0. |
| `diameter` | `T` | m | inside diameter in m | Finite and more than 0. Do not give mm. |
| `c` | `T` | none | Hazen-Williams roughness number, no unit | Finite and more than 0. |

- **Result:** type `[2]T`. A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope (never below 0).
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: `q` is not finite. It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite in the number type. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The Hazen-Williams power law of the flow, with its exact slope.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.HazenWilliamsLoss(0.05, 100, 0.3, 130)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("loss=%.6f slope=%.6f\n", r[0], r[1])
}
```

```text
loss=0.178206 slope=6.600220
```

### `Reynolds`

- **In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

- **Call:** `Reynolds[T Float](q, diameter, viscosity T) (T, error)`. For single precision, pass `float32` values, or write `Reynolds[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` | m^3/s | flow in m^3/s | Finite. The sign is ignored. |
| `diameter` | `T` | m | inside diameter in m | Finite and more than 0. |
| `viscosity` | `T` | m^2/s | kinematic viscosity of the water in m^2/s | Finite and more than 0. Do not give dynamic viscosity. |

- **Result:** type `T`. The Reynolds number, no unit.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: `q` is not finite. It also fails when `diameter` or `viscosity` is not finite or is not more than 0, or when the result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** Flow speed times diameter, divided by the viscosity.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.Reynolds(0.05, 0.3, 1e-6)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("re=%.6f\n", r)
}
```

```text
re=212206.590789
```

### `DarcyFrictionFactor`

- **In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

- **Call:** `DarcyFrictionFactor[T Float](re, relRoughness T) (T, error)`. For single precision, pass `float32` values, or write `DarcyFrictionFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | none | Reynolds number, no unit | Finite and more than 0. |
| `relRoughness` | `T` | none | wall roughness divided by diameter, no unit | Finite and 0 or more. Do not give the roughness in m. |

- **Result:** type `T`. The Darcy friction factor, no unit.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: `re` is not finite or is not more than 0. It also fails when `rel_roughness` is not finite or is below 0, or when the result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** A straight formula for smooth flow, the Swamee-Jain formula for turbulent flow, and a smooth blend between them.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.DarcyFrictionFactor(200000, 0.0005)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("f=%.6f\n", r)
}
```

```text
f=0.018933
```

### `DarcyWeisbachLoss`

- **In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

- **Call:** `DarcyWeisbachLoss[T Float](q, length, diameter, roughness, viscosity T) ([2]T, error)`. For single precision, pass `float32` values, or write `DarcyWeisbachLoss[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` | m^3/s | flow in m^3/s | Finite. |
| `length` | `T` | m | pipe length in m | Finite and more than 0. |
| `diameter` | `T` | m | inside diameter in m | Finite and more than 0. |
| `roughness` | `T` | m | wall roughness in m | Finite and 0 or more. Do not give mm or a relative value. |
| `viscosity` | `T` | m^2/s | kinematic viscosity in m^2/s | Finite and more than 0. |

- **Result:** type `[2]T`. A pair `[h, dh/dq]`: the head loss in m and its slope.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: `q` is not finite. It also fails when `length`, `diameter` or `viscosity` is not finite or is not more than 0, when `roughness` is not finite or is below 0, or when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The Darcy-Weisbach formula with the friction factor of `darcy_friction_factor`.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.DarcyWeisbachLoss(0.05, 100, 0.3, 0.00015, 1e-6)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("loss=%.6f slope=%.6f\n", r[0], r[1])
}
```

```text
loss=0.160160 slope=6.127628
```

### `ManningLoss`

- **In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

- **Call:** `ManningLoss[T Float](q, length, diameter, n T) ([2]T, error)`. For single precision, pass `float32` values, or write `ManningLoss[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` | m^3/s | flow in m^3/s | Finite. |
| `length` | `T` | m | pipe length in m | Finite and more than 0. |
| `diameter` | `T` | m | inside diameter in m | Finite and more than 0. |
| `n` | `T` | s | Manning roughness in s/m^(1/3) | Finite and more than 0. Do not give a Hazen-Williams C. |

- **Result:** type `[2]T`. A pair `[h, dh/dq]`: the head loss in m and its slope.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: `q` is not finite. It also fails when `length`, `diameter` or `n` is not finite or is not more than 0, or when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The Manning formula for a pipe that is full.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.ManningLoss(0.05, 100, 0.3, 0.013)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("loss=%.6f slope=%.6f\n", r[0], r[1])
}
```

```text
loss=0.267350 slope=10.694001
```

### `MinorLoss`

- **In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

- **Call:** `MinorLoss[T Float](q, diameter, k T) ([2]T, error)`. For single precision, pass `float32` values, or write `MinorLoss[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` | m^3/s | flow in m^3/s | Finite. |
| `diameter` | `T` | m | inside diameter in m | Finite and more than 0. |
| `k` | `T` | none | loss coefficient of the fitting, no unit | Finite and 0 or more. It is not a length. |

- **Result:** type `[2]T`. A pair `[h, dh/dq]`: the head loss in m and its slope.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: `q` is not finite. It also fails when `diameter` is not finite or is not more than 0, when `k` is not finite or is below 0, or when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The loss is `k` times the velocity head of the flow.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.MinorLoss(0.05, 0.3, 2.5)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("loss=%.6f slope=%.6f\n", r[0], r[1])
}
```

```text
loss=0.063777 slope=2.551083
```

### `PipeLoss`

- **In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

- **Call:** `PipeLoss[T Float](law Law[T], pipe *Pipe[T], q T) ([2]T, error)`. For single precision, pass `float32` values, or write `PipeLoss[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | `Law[T]` | see fields | the law to use: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s, more than 0) or Chezy-Manning | none stated |
| `pipe` | `*Pipe[T]` | see fields | the pipe data | `length`, `diameter` and `roughness` are finite and more than 0. `minor_loss` is finite and 0 or more. The roughness is a C value, a wall roughness in m or a Manning n, as `law` says. |
| `q` | `T` | m^3/s | flow in m^3/s | Finite. |

- **Result:** type `[2]T`. A pair `[h, dh/dq]`: the head loss in m and its slope.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: The viscosity of the law is not finite or is not more than 0. It also fails when the pipe data are out of range, when `q` is not finite, or when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The chosen law gives the main loss. The loss of the fittings is added when `minor_loss` is more than 0.
- **Example:** a short call and its printed result.

```go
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
```

```text
loss=0.178206 slope=6.600220
```

### `PumpCurveOnePoint`

- **In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

- **Call:** `PumpCurveOnePoint[T Float](flow, head T) ([3]T, error)`. For single precision, pass `float32` values, or write `PumpCurveOnePoint[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flow` | `T` | m^3/s | design flow in m^3/s | Finite and more than 0. |
| `head` | `T` | m | design head in m | Finite and more than 0. |

- **Result:** type `[3]T`. The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2).
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: `flow` or `head` is not finite or is not more than 0. It also fails when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The head at no flow is 4/3 of the design head. The head falls to 0 at twice the design flow.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.PumpCurveOnePoint(0.02, 30)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("h0=%.6f r=%.6f c=%.6f\n", r[0], r[1], r[2])
}
```

```text
h0=40.000000 r=25000.000000 c=2.000000
```

### `PumpCurveThreePoints`

- **In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

- **Call:** `PumpCurveThreePoints[T Float](points [3][2]T) ([3]T, error)`. For single precision, pass `float32` values, or write `PumpCurveThreePoints[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | `[3][2]T` | see fields | three pairs `[flow, head]` | Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0). |

- **Result:** type `[3]T`. The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: A value is not finite, the first flow is not 0, the flows do not rise, or the heads do not fall. It also fails when `r` or `c` is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** It solves for the drop factor and the exponent so that the curve goes through the three points.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.PumpCurveThreePoints([3][2]float64{{0, 40}, {0.02, 30}, {0.04, 12}})
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("h0=%.6f r=%.6f c=%.6f\n", r[0], r[1], r[2])
}
```

```text
h0=40.000000 r=3339.609002 c=1.485427
```

### `PumpGain`

- **In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

- **Call:** `PumpGain[T Float](curve [3]T, speed, q T) ([2]T, error)`. For single precision, pass `float32` values, or write `PumpGain[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `[3]T` | see fields | `[h0, r, c]` from a curve function | All values are finite. `h0` is more than 0, `r` is 0 or more and `c` is more than 0. |
| `speed` | `T` | none | speed as a ratio of the full speed (1 is full speed), no unit | Finite and more than 0. Do not give rpm. |
| `q` | `T` | m^3/s | flow in m^3/s | Finite and 0 or more. |

- **Result:** type `[2]T`. A pair `[h, dh/dq]`: the head gain in m and its slope (never above 0).
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: `curve`, `speed` or `q` is out of range. It also fails when a result is not finite (the slope at no flow when `c` is below 1). To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The curve at full speed, scaled with the pump affinity laws.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.PumpGain([3]float64{40, 25000, 2}, 1, 0.02)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("gain=%.6f slope=%.6f\n", r[0], r[1])
}
```

```text
gain=30.000000 slope=-1000.000000
```

### `EmitterFlow`

- **In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

- **Call:** `EmitterFlow[T Float](coefficient, exponent, pressure T) ([2]T, error)`. For single precision, pass `float32` values, or write `EmitterFlow[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coefficient` | `T` | m^3/s | flow in m^3/s at 1 m of pressure head | Finite and 0 or more. |
| `exponent` | `T` | none | power of the pressure, no unit | Finite and more than 0. |
| `pressure` | `T` | m | pressure head in m | Finite. Do not give Pa. |

- **Result:** type `[2]T`. A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: `coefficient` is not finite or is below 0. It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** A power law of the pressure head.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.EmitterFlow(0.5, 0.5, 20)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("flow=%.6f slope=%.6f\n", r[0], r[1])
}
```

```text
flow=2.236068 slope=0.055902
```

### `PressureDemand`

- **In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

- **Call:** `PressureDemand[T Float](required, pMin, pRequired, pressure, exponent T) ([2]T, error)`. For single precision, pass `float32` values, or write `PressureDemand[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `required` | `T` | m^3/s | full demand in m^3/s | Finite and 0 or more. |
| `pMin` | `T` | m | pressure head in m at or below which the flow is 0 | Finite. |
| `pRequired` | `T` | m | pressure head in m at or above which the flow is the full demand | Finite and more than `p_min`. |
| `pressure` | `T` | m | the pressure head in m | Finite. It is the fourth argument. |
| `exponent` | `T` | none | power for the range between the two limits, no unit | Finite and more than 0. |

- **Result:** type `[2]T`. A pair `[q, dq/dp]`: the flow in m^3/s and its slope.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: `required` is not finite or is below 0. It also fails when a pressure is not finite, when `p_required` is not more than `p_min`, when `exponent` is not finite or is not more than 0, or when a result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** Between the two limits the flow is the full demand times a power of the share of the pressure range.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.PressureDemand(0.01, 0, 20, 10, 0.5)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("demand=%.6f slope=%.6f\n", r[0], r[1])
}
```

```text
demand=0.007071 slope=0.000354
```

### `TankArea`

- **In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

- **Call:** `TankArea[T Float](tank *Tank[T]) (T, error)`. For single precision, pass `float32` values, or write `TankArea[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | `*Tank[T]` | see fields | the tank data | Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0. |

- **Result:** type `T`. The area in m^2.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: A field of the tank is out of range. It also fails when the area is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** Pi times the diameter squared, divided by 4.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	tank := fluidnetwork.Tank[float64]{Elevation: 10, InitLevel: 2, MinLevel: 0.5, MaxLevel: 5, Diameter: 6}
	r, err := fluidnetwork.TankArea(&tank)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("area=%.6f\n", r)
}
```

```text
area=28.274334
```

### `TankVolume`

- **In plain words:** Tells you how much water a round tank holds at a given level.

- **Call:** `TankVolume[T Float](tank *Tank[T], level T) (T, error)`. For single precision, pass `float32` values, or write `TankVolume[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | `*Tank[T]` | see fields | the tank data, as for `tank_area` | none stated |
| `level` | `T` | m | water depth above the tank bottom in m | Finite and from `min_level` to `max_level`. |

- **Result:** type `T`. The volume in m^3.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: A field of the tank is out of range. It also fails when `level` is not finite or is outside the limits, or when the volume is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The area times the level.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	tank := fluidnetwork.Tank[float64]{Elevation: 10, InitLevel: 2, MinLevel: 0.5, MaxLevel: 5, Diameter: 6}
	r, err := fluidnetwork.TankVolume(&tank, 3)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("volume=%.6f\n", r)
}
```

```text
volume=84.823002
```

### `TankStep`

- **In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

- **Call:** `TankStep[T Float](tank *Tank[T], level, inflow, dt T) (T, error)`. For single precision, pass `float32` values, or write `TankStep[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | `*Tank[T]` | see fields | the tank data, as for `tank_area` | none stated |
| `level` | `T` | m | the present depth in m | Finite and from `min_level` to `max_level`. |
| `inflow` | `T` | m^3/s | net flow into the tank in m^3/s | Finite. A negative value means the tank drains. |
| `dt` | `T` | s | time step in s | Finite and more than 0. |

- **Result:** type `T`. The new level in m. It stays between `min_level` and `max_level`.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: A field of the tank is out of range or `level` is out of range. It also fails when `inflow` is not finite, when `dt` is not finite or is not more than 0, or when the level is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The level changes by the inflow times `dt`, divided by the area. Then the level is cut to the limits.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	tank := fluidnetwork.Tank[float64]{Elevation: 10, InitLevel: 2, MinLevel: 0.5, MaxLevel: 5, Diameter: 6}
	r, err := fluidnetwork.TankStep(&tank, 3, 0.01, 600)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("level=%.6f\n", r)
}
```

```text
level=3.212207
```

### `PatternFactor`

- **In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

- **Call:** `PatternFactor[T Float](factors []T, step, time T) (T, error)`. For single precision, pass `float32` values, or write `PatternFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `factors` | `[]T` | see fields | the pattern, one or more values with no unit | Each value is finite and 0 or more. |
| `step` | `T` | s | the time that one value lasts, in s | Finite and more than 0. |
| `time` | `T` | s | the time in s | Finite and 0 or more. |

- **Result:** type `T`. The multiplier, no unit.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: `factors` is empty or holds a bad value. It also fails when `step` is not finite or is not more than 0, when `time` is not finite or is below 0, or when the result is not finite. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** It counts how many steps have passed and takes that value of the list. The list starts again at its end.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	r, err := fluidnetwork.PatternFactor([]float64{0.8, 1.2, 1}, 3600, 5000)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("factor=%.6f\n", r)
}
```

```text
factor=1.200000
```

### `GgaSolve`

- **In plain words:** Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known.

- **Call:** `GgaSolve[T Float](net *Network[T], loss func(int, T) ([2]T, error), options *Options[T], work, heads, flows []T) (Stats[T], error)`. For single precision, pass `float32` values, or write `GgaSolve[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | `*Network[T]` | see fields | the network: junctions (elevation in m, demand in m^3/s), fixed-head nodes (head in m) and pipes | All values are finite and the pipe data are valid. |
| `loss` | `func(int, T) ([2]T, error)` | see fields | a function that gives `[h, dh/dq]` for a pipe and a flow, for example one that calls `pipe_loss` | none stated |
| `options` | `*Options[T]` | see fields | the stop rule | `tolerance` is finite and more than 0. `max_iterations` is 1 or more. |
| `work` | `[]T` | none | `work` holds at least `work_len` values | Length as the meaning says. |
| `heads` | `[]T` | m | `heads` holds one value for each junction | Length as the meaning says. |
| `flows` | `[]T` | m^3/s | `flows` holds one value for each pipe | Length as the meaning says. |

- **Result:** type `Stats[T]`. The heads in m and the flows in m^3/s in your buffers, with the number of rounds and the last change. The result `Stats[T]` has the fields `Iterations` (rounds) and `Change` (last change).
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: The network, the options or a buffer length is not valid, or `loss` fails. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*SingularError`, test with `errors.Is(err, fluidnetwork.ErrSingular)`. Cause: A junction has no path of open pipes to a fixed-head node. To correct: Join the junction to a fixed-head node with an open pipe.
  - `*NoConvergenceError`, test with `errors.Is(err, fluidnetwork.ErrNoConvergence)`. Cause: The solve did not settle within `max_iterations` rounds. To correct: Raise `max_iterations`, make `tolerance` larger, or check the network data.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** The global gradient method: it guesses the flows and improves them in rounds until the change is small.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	pipe := fluidnetwork.Pipe[float64]{Start: 1, End: 0, Length: 100, Diameter: 0.3, Roughness: 130, Open: true}
	net := fluidnetwork.Network[float64]{
		Junctions: []fluidnetwork.Junction[float64]{{Elevation: 0, Demand: 0.01}},
		Fixed:     []fluidnetwork.FixedHead[float64]{{Head: 50}},
		Pipes:     []fluidnetwork.Pipe[float64]{pipe},
	}
	law := fluidnetwork.HazenWilliams[float64]()
	loss := func(i int, q float64) ([2]float64, error) {
		return fluidnetwork.PipeLoss(law, &net.Pipes[i], q)
	}
	options := fluidnetwork.Options[float64]{Tolerance: 1e-8, MaxIterations: 50}
	work := make([]float64, fluidnetwork.WorkLen(1, 1))
	heads := make([]float64, 1)
	flows := make([]float64, 1)
	stats, err := fluidnetwork.GgaSolve(&net, loss, &options, work, heads, flows)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("head=%.6f flow=%.6f rounds=%d\n", heads[0], flows[0], stats.Iterations)
}
```

```text
head=49.990952 flow=0.010000 rounds=3
```

### `EpsRun`

- **In plain words:** Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling.

- **Call:** `EpsRun[T Float](model *EpsModel[T], options *Options[T], buffers EpsBuffers[T], results EpsResults[T]) error`. For single precision, pass `float32` values, or write `EpsRun[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `*EpsModel[T]` | see fields | the network, the tanks, the demand pattern and the steps | Times in s, levels and heads in m, flows in m^3/s. |
| `hydraulicStep` | `T` | s | length of one step in s | Finite and more than 0. |
| `patternStep` | `T` | s | length of one pattern value in s | Finite and more than 0. |
| `steps` | `int` | count | number of steps | 1 or more. The pattern is not empty and has values of 0 or more. |
| `options` | `*Options[T]` | see fields | as for `gga_solve` | none stated |
| buffers, results | `EpsBuffers[T]`, `EpsResults[T]` | see fields | Buffers and result arrays that you own, with the sizes that the types `EpsBuffers` and `EpsResults` say. | Sizes as the types say. |

- **Result:** type `error`. The heads, flows and tank levels for every step, in your arrays.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: The network, the options or a buffer length is not valid, or `loss` fails. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*SingularError`, test with `errors.Is(err, fluidnetwork.ErrSingular)`. Cause: A junction has no path of open pipes to a fixed-head node. To correct: Join the junction to a fixed-head node with an open pipe.
  - `*NoConvergenceError`, test with `errors.Is(err, fluidnetwork.ErrNoConvergence)`. Cause: The solve did not settle within `max_iterations` rounds. To correct: Raise `max_iterations`, make `tolerance` larger, or check the network data.
  - `*NoValueError`, test with `errors.Is(err, fluidnetwork.ErrNoValue)`. Cause: The result is not a finite number in the number type. To correct: Use smaller or more normal inputs. The result must fit in the number type; `float32` has a smaller range than `float64`.
- **Method:** For each step it sets the demands from the pattern, solves the network with `gga_solve`, and moves each tank with the rule of `tank_step`.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	model := fluidnetwork.EpsModel[float64]{
		Junctions:  []fluidnetwork.Junction[float64]{{Elevation: 0, Demand: 0.01}},
		Reservoirs: []fluidnetwork.FixedHead[float64]{{Head: 50}},
		Tanks:      []fluidnetwork.Tank[float64]{{Elevation: 20, InitLevel: 2, MinLevel: 0.5, MaxLevel: 5, Diameter: 6}},
		Pipes: []fluidnetwork.Pipe[float64]{
			{Start: 1, End: 0, Length: 100, Diameter: 0.3, Roughness: 130, Open: true},
			{Start: 0, End: 2, Length: 100, Diameter: 0.3, Roughness: 130, Open: true},
		},
		Law: fluidnetwork.HazenWilliams[float64](), Pattern: []float64{1, 1.5}, PatternStep: 3600, HydraulicStep: 3600, Steps: 2,
	}
	options := fluidnetwork.Options[float64]{Tolerance: 1e-8, MaxIterations: 50}
	buffers := fluidnetwork.EpsBuffers[float64]{
		Work:      make([]float64, fluidnetwork.WorkLen(1, 2)),
		Junctions: make([]fluidnetwork.Junction[float64], 1),
		Fixed:     make([]fluidnetwork.FixedHead[float64], 2),
	}
	results := fluidnetwork.EpsResults[float64]{Heads: make([]float64, 2), Flows: make([]float64, 4), Levels: make([]float64, 3)}
	if err := fluidnetwork.EpsRun(&model, &options, buffers, results); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("heads=%.6f %.6f\n", results.Heads[0], results.Heads[1])
	fmt.Printf("levels=%.6f %.6f %.6f\n", results.Levels[0], results.Levels[1], results.Levels[2])
}
```

```text
heads=35.754355 37.150267
levels=2.000000 5.000000 5.000000
```

### `InpCounts`

- **In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

- **Call:** `InpCounts(text string) (Counts, error)`. For single precision, pass `float32` values, or write `InpCounts[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `string` | see fields | the file content as UTF-8 text | It is not a path. |

- **Result:** type `Counts`. The number of junctions, reservoirs, tanks and pipes. The fields are `Junctions`, `Reservoirs`, `Tanks` and `Pipes`.
- **Errors:**
  - `*ParseError`, test with `errors.Is(err, fluidnetwork.ErrParse)`. Cause: A section header is bad, or a data line comes before any section. It does not check the numbers. To correct: Correct the line that the error names.
- **Method:** It scans the lines of the core sections and counts the data lines.
- **Example:** a short call and its printed result.

```go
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
```

```text
junctions=1 reservoirs=1 tanks=0 pipes=1
```

### `InpRead`

- **In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

- **Call:** `InpRead[T Float](text string, t *InpTables[T]) (InpOptions, error)`. For single precision, pass `float32` values, or write `InpRead[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `string` | see fields | the file content as UTF-8 text | none stated |
| `tables` | `*InpTables[T]` | see fields | buffers that you own, with the lengths that `inp_counts` gave | Every number in the file must be finite in the number type. |

- **Result:** type `InpOptions`. The ids, junctions, reservoirs, tanks and pipes in your buffers, with the flow unit and the loss formula of the file. The numbers are not converted. The default flow unit is gallons per minute. `InpOptions` has the fields `Units` and `Headloss`.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: A buffer has the wrong length, or the file has a format error. After an error the buffers can hold partial values. To correct: Change the input so that it is inside the limits of the Inputs table.
  - `*ParseError`, test with `errors.Is(err, fluidnetwork.ErrParse)`. Cause: A buffer has the wrong length, or the file has a format error. After an error the buffers can hold partial values. To correct: Correct the line that the error names.
- **Method:** It reads the lines of each section in turn and fills the buffers.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	text := "[JUNCTIONS]\nJ1 10 0.5\n\n[RESERVOIRS]\nR1 50\n\n[PIPES]\nP1 R1 J1 100 300 130 0 Open\n\n[OPTIONS]\nUnits LPS\n"
	tables := fluidnetwork.InpTables[float64]{
		JunctionIDs: make([]string, 1), ReservoirIDs: make([]string, 1), PipeIDs: make([]string, 1),
		Junctions: make([]fluidnetwork.Junction[float64], 1), Reservoirs: make([]fluidnetwork.FixedHead[float64], 1),
		Pipes: make([]fluidnetwork.Pipe[float64], 1),
	}
	opts, err := fluidnetwork.InpRead(text, &tables)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("units=%d ids=%s %s %s\n", opts.Units, tables.JunctionIDs[0], tables.ReservoirIDs[0], tables.PipeIDs[0])
	fmt.Printf("demand=%.6f head=%.6f length=%.6f\n", tables.Junctions[0].Demand, tables.Reservoirs[0].Head, tables.Pipes[0].Length)
}
```

```text
units=5 ids=J1 R1 P1
demand=0.500000 head=50.000000 length=100.000000
```

### `FlowUnitFactor`

- **In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

- **Call:** `FlowUnitFactor[T Float](units FlowUnits) T`. For single precision, pass `float32` values, or write `FlowUnitFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `units` | `FlowUnits` | none | the flow unit that `inp_read` returned (for example gallons per minute or litres per second) | none stated |

- **Result:** type `T`. The factor. Multiply a file flow by it to get m^3/s.
- **Errors:** none. The function never fails. `FlowUnitFactor` gives NaN for a unit code outside the list.
- **Method:** A fixed table of exact unit definitions.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	fmt.Printf("factor=%.6f\n", fluidnetwork.FlowUnitFactor[float64](fluidnetwork.LPS))
}
```

```text
factor=0.001000
```

### `WorkLen`

- **In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

- **Call:** `WorkLen(junctions, pipes int) int`. For single precision, pass `float32` values, or write `WorkLen[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `junctions` | `int` | see fields | the number of junctions | A count, 0 or more. |
| `pipes` | `int` | see fields | the number of pipes | A count, 0 or more. Keep both counts small enough that the result fits in the integer type. |

- **Result:** type `int`. The length of the work buffer, as a count of values.
- **Errors:** none. The function never fails.
- **Method:** The number of junctions squared, plus the number of junctions, plus two times the number of pipes.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	fmt.Printf("work_len=%d\n", fluidnetwork.WorkLen(3, 2))
}
```

```text
work_len=16
```

### `CheckSlices`

- **In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

- **Call:** `CheckSlices[T Float](net *Network[T], work, heads, flows []T) error`. For single precision, pass `float32` values, or write `CheckSlices[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | `*Network[T]` | see fields | the network | Only the counts of junctions and pipes are used. |
| `work` | `[]T` | see fields | the work buffer | It holds at least `work_len` values. A longer buffer is fine. |
| `heads` | `[]T` | see fields | one value for each junction | Fixed-head nodes are not counted. |
| `flows` | `[]T` | see fields | one value for each pipe | Closed pipes are counted. |

- **Result:** type `error`. Nothing, when all sizes are right.
- **Errors:**
  - `*InvalidInputError`, test with `errors.Is(err, fluidnetwork.ErrInvalidInput)`. Cause: `work` is shorter than `work_len`, `heads` does not have one value for each junction, or `flows` does not have one value for each pipe. It checks them in this order. To correct: Change the input so that it is inside the limits of the Inputs table.
- **Method:** It compares the lengths of the buffers with the counts of the network.
- **Example:** a short call and its printed result.

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() {
	pipe := fluidnetwork.Pipe[float64]{Start: 1, End: 0, Length: 100, Diameter: 0.3, Roughness: 130, Open: true}
	net := fluidnetwork.Network[float64]{
		Junctions: []fluidnetwork.Junction[float64]{{Elevation: 0, Demand: 0.01}},
		Fixed:     []fluidnetwork.FixedHead[float64]{{Head: 50}},
		Pipes:     []fluidnetwork.Pipe[float64]{pipe},
	}
	work := make([]float64, fluidnetwork.WorkLen(1, 1))
	heads := make([]float64, 1)
	flows := make([]float64, 1)
	if err := fluidnetwork.CheckSlices(&net, work, heads, flows); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println("sizes ok")
}
```

```text
sizes ok
```

## Errors

Each function that can fail returns an error value as its last result. There are five error types. Test a category with `errors.Is` and a sentinel value. Read the fields with `errors.As`.

| Go sentinel | Go type | Fields | Meaning |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | An input is outside its limits. |
| `ErrSingular` | `*SingularError` | `Junction` | A junction has no path to a fixed-head node. |
| `ErrNoConvergence` | `*NoConvergenceError` | `Iterations` | The solve did not settle. |
| `ErrNoValue` | `*NoValueError` | `Reason` | A result is not finite in the number type. |
| `ErrParse` | `*ParseError` | `Line`, `Reason` | A line of the network file is wrong. `Line` starts at 1. |

```go
if errors.Is(err, fluidnetwork.ErrSingular) {
	var s *fluidnetwork.SingularError
	errors.As(err, &s)
	fmt.Println("check junction", s.Junction)
}
```

## Number types

- **`T`:** `float32` or `float64`. The type set `Float` also allows types built on them. Go infers `T` from the arguments. Write `Reynolds[float32](...)` to choose it.
- **`[2]T`:** a value and its slope.
- **`[3]T`:** the three numbers of a pump curve.
- **`int`:** counts, indexes and `MaxIterations`.
- **`FlowUnits`:** an integer code for a flow unit of a network file: `CFS`, `GPM`, `MGD`, `IMGD`, `AFD`, `LPS`, `LPM`, `MLD`, `CMH`, `CMD`.

## Accuracy

The test data are rows of inputs and expected results from independent calculations. A report in the repository lists the comparison of the Rust library: 1432 rows for `float64` and 1432 rows for `float32`. For each function it gives `worst`: the largest error, measured in units of the rounding step of the number type times the size of the values. The largest `worst` value in the report is 2279.000 (function `gga_solve`, type `f64`). Each test row has its own bound, and every result stays inside it. A match with the test rows does not prove the accuracy for every real network.

The Go functions follow the steps of the Rust code. The functions of Go's `math` package are not the `libm` algorithms, and Go computes `float32` results in `float64`. A Go result can differ from the Rust result in the last bits.

The batch functions are in the Rust library only.
Not in this language: batch_kernel, force_scalar_kernel, reynolds_batch, minor_loss_batch

## Release notes

The newest entry is first. Only changes that a Go user can see are listed.

- **Go module v0.1.2:** Install it with `go get ricemath.com/fluid-network@v0.1.2`. You can also build it from a checkout of the `go/` folder, as the Install section shows.
- **Rust 0.1.1 (2026-12-08):** The Go package ports the functions of this Rust release.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/CHANGELOG.md).

## Help

To report a fault or ask a question, open an issue: [issues page](https://github.com/ricemath/ricemath-fluid-network/issues).

## Technical notes

- Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [go/CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/CHANGELOG.md).
- Package documentation: https://pkg.go.dev/ricemath.com/fluid-network
- Maintainer notes, checks and tests: [docs/go.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/go.md).
- The code of the page examples runs in the test `TestReadmeExamplesRun` in `go/readme_test.go`.
- A product that feeds a sum is written `T(x*y) + z`, so that no architecture fuses it into an FMA.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The C control operations are methods of `Controls[T]`: `Controls.ApplyTime`,
`Controls.ApplyPressure` and `Controls.ApplyRules`. Create a checked control set with
`NewControls`; the methods report whether any link changed. `ApplyRules` reads the
current links and writes the result to the separate next-state slice.
