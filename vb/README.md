# ricemath-fluid-network for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. Engineers use it to check a pipe plan before they build it. Developers use it to put these calculations in their own programs.

This page is for Visual Basic .NET (VB.NET) on .NET 10 or later. A Visual Basic program calls the assembly `RiceMath.FluidNetwork`, the same assembly as the page [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md). It has no second wrapper. VBA in Office (Excel, Word and others) is not covered here. For Excel, read the page [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md).

## Install

The package is not on a package index today. Build the C library and the assembly from the source. Run these commands in a copy of the repository:

```
cargo build --release -p ricemath-fluid-network-capi
dotnet build csharp/src/RiceMath.FluidNetwork.csproj
export RICEMATH_FLUID_NETWORK_LIB=<path of the copy>/target/release/libricemath_fluid_network_capi.so
```

Add a project reference to `csharp/src/RiceMath.FluidNetwork.csproj` in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="<path of the copy>/csharp/src/RiceMath.FluidNetwork.csproj" />
</ItemGroup>
```

The environment variable `RICEMATH_FLUID_NETWORK_LIB` names the file of the C library. On macOS, the file ends in `.dylib`. On Windows, the file is `ricemath_fluid_network_capi.dll`.

## Quick start

This program gets the loss of a pipe. Then it calculates a Reynolds number with a standard deviation for each input. Then it shows an error.

```vb
Imports System
Imports System.Globalization
Imports RiceMath.FluidNetwork

Module Example
    Sub Main()
        Dim inv As CultureInfo = CultureInfo.InvariantCulture
        ' flow 0.3 m^3/s, length 1000 m, diameter 0.3 m, Hazen-Williams coefficient 130
        Dim loss As Pair = FluidNetwork.HazenWilliamsLoss(0.3, 1000.0, 0.3, 130.0)
        Console.WriteLine("loss " & loss.First.ToString("F6", inv) & " m, slope " & loss.Second.ToString("F6", inv))

        ' flow, diameter and viscosity, each with a standard deviation
        Dim re As Uncertain = FluidNetwork.Reynolds(New Measured(0.01, 0.0001), New Measured(0.1, 0.001), New Measured(0.000001, 0.00000001))
        Console.WriteLine("reynolds " & re.Value.ToString("F3", inv) & " +/- " & re.StdDev.ToString("F3", inv))

        Try
            FluidNetwork.HazenWilliamsLoss(0.3, 1000.0, -1.0, 130.0)
        Catch ex As FluidNetworkException
            Console.WriteLine("rejected: " & ex.Kind.ToString() & " in " & ex.Field)
        End Try
    End Sub
End Module
```

Output:

```text
loss 49.197497 m, slope 303.688255
reynolds 127323.954 +/- 2205.316
rejected: InvalidInput in diameter
```

## Errors

A call that the library rejects throws `FluidNetworkException`. Catch it with `Catch ex As FluidNetworkException`. Read these parts of it:

- `Kind` is the error kind as an `ErrorKind` value.
- `Field` is the name of the input at fault. It is empty when the library gives none.
- `Reason` is a short text from the library.
- `Argument` is the place of the faulty argument, or empty.
- `Expected`, `Found` and `Index` are counts, and `ExpectedValue` and `FoundValue` are values. Each is empty when the library gives none.

The program goes on after the exception.

## Numbers with a standard deviation

For each function that takes numbers, a second method takes one `Measured(value, standardDeviation)` for each input, in the order of the plain call. `Measured.Exact(x)` is an input with no uncertainty. The result is an `Uncertain` value. It has `Value` (the same number as the plain call), `StdDev`, `Gradient` and `Warnings`. A function with more than one output gives an array of results.

A warning is not a failure: you get the full result with a note. For example, `near_limit: diameter` tells you that an input is close to a limit of the function. Read the notes in `Warnings`. A `StdDev` that is negative, infinite or not a number throws `FluidNetworkException` with kind `InvalidStdDev`. An output that is not available has `IsAvailable` set to `False`. To read its `Value` throws `FluidNetworkException` with kind `UnavailableOutput` and the reason. See [numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Functions

Each method has a form for `Double` and, where the library has one, a form with `Single` arguments. A slice is an array: Visual Basic gives an array where the method takes a `ReadOnlySpan`. The units are SI: lengths and heads in m, flows in m^3/s and times in s. The methods are safe to call from more than one thread.

| Function | Method |
|---|---|
| `work_len` | `FluidNetwork.WorkLen` |
| `darcy_friction_factor` | `FluidNetwork.DarcyFrictionFactor` |
| `darcy_weisbach_loss` | `FluidNetwork.DarcyWeisbachLoss` |
| `reynolds` | `FluidNetwork.Reynolds` |
| `emitter_flow` | `FluidNetwork.EmitterFlow` |
| `pressure_demand` | `FluidNetwork.PressureDemand` |
| `hazen_williams_loss` | `FluidNetwork.HazenWilliamsLoss` |
| `hazen_williams_resistance` | `FluidNetwork.HazenWilliamsResistance` |
| `flow_unit_factor` | `FluidNetwork.FlowUnitFactor` |
| `inp_counts` | `FluidNetwork.InpCounts` |
| `pipe_loss` | `FluidNetwork.PipeLoss` |
| `manning_loss` | `FluidNetwork.ManningLoss` |
| `minor_loss` | `FluidNetwork.MinorLoss` |
| `pump_curve_one_point` | `FluidNetwork.PumpCurveOnePoint` |
| `pump_curve_three_points` | `FluidNetwork.PumpCurveThreePoints` |
| `pump_gain` | `FluidNetwork.PumpGain` |
| `pattern_factor` | `FluidNetwork.PatternFactor` |
| `tank_area` | `FluidNetwork.TankArea` |
| `tank_step` | `FluidNetwork.TankStep` |
| `tank_volume` | `FluidNetwork.TankVolume` |
| `inp_pump_read` | `FluidNetwork.InpPumpRead` |
| `inp_valve_read` | `FluidNetwork.InpValveRead` |

### work_len

**In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

Visual Basic: `FluidNetwork.WorkLen`

### darcy_friction_factor

**In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

Visual Basic: `FluidNetwork.DarcyFrictionFactor`

### darcy_weisbach_loss

**In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

Visual Basic: `FluidNetwork.DarcyWeisbachLoss`

### reynolds

**In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

Visual Basic: `FluidNetwork.Reynolds`

### emitter_flow

**In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

Visual Basic: `FluidNetwork.EmitterFlow`

### pressure_demand

**In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

Visual Basic: `FluidNetwork.PressureDemand`

### hazen_williams_loss

**In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

Visual Basic: `FluidNetwork.HazenWilliamsLoss`

### hazen_williams_resistance

**In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

Visual Basic: `FluidNetwork.HazenWilliamsResistance`

### flow_unit_factor

**In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

Visual Basic: `FluidNetwork.FlowUnitFactor`

### inp_counts

**In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

Visual Basic: `FluidNetwork.InpCounts`

### pipe_loss

**In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

Visual Basic: `FluidNetwork.PipeLoss`

### manning_loss

**In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

Visual Basic: `FluidNetwork.ManningLoss`

### minor_loss

**In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

Visual Basic: `FluidNetwork.MinorLoss`

### pump_curve_one_point

**In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

Visual Basic: `FluidNetwork.PumpCurveOnePoint`

### pump_curve_three_points

**In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

Visual Basic: `FluidNetwork.PumpCurveThreePoints`

### pump_gain

**In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

Visual Basic: `FluidNetwork.PumpGain`

### pattern_factor

**In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

Visual Basic: `FluidNetwork.PatternFactor`

### tank_area

**In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

Visual Basic: `FluidNetwork.TankArea`

### tank_step

**In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

Visual Basic: `FluidNetwork.TankStep`

### tank_volume

**In plain words:** Tells you how much water a round tank holds at a given level.

Visual Basic: `FluidNetwork.TankVolume`

### inp_pump_read

**In plain words:** Reads one pump of the PUMPS section of a network file.

Visual Basic: `FluidNetwork.InpPumpRead`

### inp_valve_read

**In plain words:** Reads one valve of the VALVES section of a network file.

Visual Basic: `FluidNetwork.InpValveRead`

Not in this language: check_slices batch_kernel minor_loss_batch reynolds_batch eps_run eps_run_curve_euler eps_run_curve_trap gga_solve inp_read force_scalar_kernel

## Release notes

No release yet.

The measured tank fill and event forms are available in Rust. Their bindings come with a separate language task.
Not in this language: tank_fill_time_u, tank_event_time_lin_u, event_step_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
