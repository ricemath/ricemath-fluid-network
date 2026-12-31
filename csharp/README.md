# ricemath-fluid-network for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. Engineers use it to check a pipe plan before they build it. Developers use it to put these calculations in their own programs. In C# you call it as static methods of `RiceMath.FluidNetwork.FluidNetwork`. F# and Visual Basic call the same assembly.

## Install

Run this command in your project folder:

```
dotnet add package RiceMath.FluidNetwork --version 0.1.2
```

You need .NET 10 or later. The assembly `RiceMath.FluidNetwork` calls the C library `ricemath_fluid_network_capi` through source-generated P/Invoke. It has no third-party package.

If the registry does not have this version, build it from the source:

```
cargo build --release -p ricemath-fluid-network-capi
dotnet build csharp/src/RiceMath.FluidNetwork.csproj
dotnet add reference <path of the copy>/csharp/src/RiceMath.FluidNetwork.csproj
export RICEMATH_FLUID_NETWORK_LIB=<path of the copy>/target/release/libricemath_fluid_network_capi.so
```

The environment variable `RICEMATH_FLUID_NETWORK_LIB` names the C library file. On macOS, the file ends in `.dylib`. On Windows, the file is `ricemath_fluid_network_capi.dll`.

The package holds the C library for each platform, so you install no other file.

The package holds the C library in `runtimes/<rid>/native/` for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The package has no file for win-arm64, because the release workflows do not build the C library for Windows on Arm. On that platform, put the C library next to your program, or give its path in the environment variable `RICEMATH_FLUID_NETWORK_LIB`.

The loader uses the file that `RICEMATH_FLUID_NETWORK_LIB` names, then the library of the package, then the system search path. The expected file is `libricemath_fluid_network_capi.so` on Linux, `libricemath_fluid_network_capi.dylib` on macOS and `ricemath_fluid_network_capi.dll` on Windows. If none works, the error message names the variable and the file.

## Quick start

This program gets the loss of a pipe, and then it shows an error.

```csharp
using RiceMath.FluidNetwork;

// flow 0.3 m^3/s, length 1000 m, diameter 0.3 m, Hazen-Williams coefficient 130
Pair loss = FluidNetwork.HazenWilliamsLoss(0.3, 1000.0, 0.3, 130.0);
Console.WriteLine($"loss {loss.First:F6} m, slope {loss.Second:F6}");
try
{
    FluidNetwork.HazenWilliamsLoss(0.3, 1000.0, -1.0, 130.0);
}
catch (FluidNetworkException error)
{
    Console.WriteLine($"rejected: {error.Kind} in {error.Field}");
}
```

Output:

```text
loss 49.197497 m, slope 303.688255
rejected: InvalidInput in diameter
```

F# calls the same assembly:

```fsharp
open RiceMath.FluidNetwork

let loss = FluidNetwork.HazenWilliamsLoss(0.3, 1000.0, 0.3, 130.0)
printfn "loss %.6f m" loss.First
```

Visual Basic calls it too:

```vb
Imports RiceMath.FluidNetwork

Module Example
    Sub Main()
        Dim loss = FluidNetwork.HazenWilliamsLoss(0.3, 1000.0, 0.3, 130.0)
        Console.WriteLine("loss " & loss.First.ToString("F6", Globalization.CultureInfo.InvariantCulture) & " m")
    End Sub
End Module
```

## Errors

A call that the library rejects throws `FluidNetworkException`. Read these parts of it:

- `Kind` is the error kind as an `ErrorKind` value.
- `Argument` is the place of the faulty argument, counted from 1, or empty.
- `Expected`, `Found` and `Index` are counts, and `ExpectedValue` and `FoundValue` are values. Each is empty when the library gives none.
- `Field` and `Reason` are text.

The program goes on after the exception. The library never gives a C status code back as a number.

## Functions

Each method has a form for `double` and, where the library has one, a form with `float` arguments for single precision. A method with no real argument has a second method with the suffix `F32` for single precision. A slice is a `ReadOnlySpan<double>` or a `ReadOnlySpan<float>`. A curve is a flat span of pairs. The units are SI: lengths and heads in m, flows in m^3/s and times in s. The methods are safe to call from more than one thread.

### work_len

**In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

C#: `nuint WorkLen(nuint junctions, nuint pipes)`; `nuint WorkLenF32(nuint junctions, nuint pipes)`

### darcy_friction_factor

**In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

C#: `double DarcyFrictionFactor(double re, double relRoughness)`; `float DarcyFrictionFactor(float re, float relRoughness)`

### darcy_weisbach_loss

**In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

C#: `Pair DarcyWeisbachLoss(double q, double length, double diameter, double roughness, double viscosity)`; `PairF32 DarcyWeisbachLoss(float q, float length, float diameter, float roughness, float viscosity)`

### reynolds

**In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

C#: `double Reynolds(double q, double diameter, double viscosity)`; `float Reynolds(float q, float diameter, float viscosity)`

### emitter_flow

**In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

C#: `Pair EmitterFlow(double coefficient, double exponent, double pressure)`; `PairF32 EmitterFlow(float coefficient, float exponent, float pressure)`

### pressure_demand

**In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

C#: `Pair PressureDemand(double required, double pMin, double pRequired, double pressure, double exponent)`; `PairF32 PressureDemand(float required, float pMin, float pRequired, float pressure, float exponent)`

### hazen_williams_loss

**In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

C#: `Pair HazenWilliamsLoss(double q, double length, double diameter, double c)`; `PairF32 HazenWilliamsLoss(float q, float length, float diameter, float c)`

### hazen_williams_resistance

**In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

C#: `double HazenWilliamsResistance(double length, double diameter, double c)`; `float HazenWilliamsResistance(float length, float diameter, float c)`

### flow_unit_factor

**In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

C#: `double FlowUnitFactor(int units)`; `float FlowUnitFactorF32(int units)`

### inp_counts

**In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

C#: `InpCounts InpCounts(ReadOnlySpan<byte> text)`; `InpCounts InpCountsF32(ReadOnlySpan<byte> text)`

### pipe_loss

**In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

C#: `Pair PipeLoss(Law law, in Pipe pipe, double q)`; `PairF32 PipeLoss(LawF32 law, in PipeF32 pipe, float q)`

### manning_loss

**In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

C#: `Pair ManningLoss(double q, double length, double diameter, double n)`; `PairF32 ManningLoss(float q, float length, float diameter, float n)`

### minor_loss

**In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

C#: `Pair MinorLoss(double q, double diameter, double k)`; `PairF32 MinorLoss(float q, float diameter, float k)`

### pump_curve_one_point

**In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

C#: `Triple PumpCurveOnePoint(double flow, double head)`; `TripleF32 PumpCurveOnePoint(float flow, float head)`

### pump_curve_three_points

**In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

C#: `Triple PumpCurveThreePoints(ReadOnlySpan<double> points)`; `TripleF32 PumpCurveThreePoints(ReadOnlySpan<float> points)`

### pump_gain

**In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

C#: `Pair PumpGain(ReadOnlySpan<double> curve, double speed, double q)`; `PairF32 PumpGain(ReadOnlySpan<float> curve, float speed, float q)`

### pattern_factor

**In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

C#: `double PatternFactor(ReadOnlySpan<double> factors, double step, double time)`; `float PatternFactor(ReadOnlySpan<float> factors, float step, float time)`

### tank_area

**In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

C#: `double TankArea(in Tank tank)`; `float TankArea(in TankF32 tank)`

### tank_step

**In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

C#: `double TankStep(in Tank tank, double level, double inflow, double dt)`; `float TankStep(in TankF32 tank, float level, float inflow, float dt)`

### tank_volume

**In plain words:** Tells you how much water a round tank holds at a given level.

C#: `double TankVolume(in Tank tank, double level)`; `float TankVolume(in TankF32 tank, float level)`

Not in this language: check_slices batch_kernel minor_loss_batch reynolds_batch eps_run eps_run_curve_euler eps_run_curve_trap gga_solve inp_read force_scalar_kernel

### inp_pump_read

**In plain words:** Reads one pump of the PUMPS section of a network file.

C#: `InpPump? InpPumpRead(ReadOnlySpan<byte> text, nuint index)` and `InpPumpReadF32`. The result is `null` when the section has no such pump. The text fields are copies.

### inp_valve_read

**In plain words:** Reads one valve of the VALVES section of a network file.

C#: `InpValve? InpValveRead(ReadOnlySpan<byte> text, nuint index)` and `InpValveReadF32`. The result is `null` when the section has no such valve. The kind codes are 0 PRV, 1 PSV, 2 PBV, 3 FCV, 4 TCV and 5 GPV.

## Numbers with an uncertainty

Plain calls do not change: same name, same arguments, same result and same error messages. This section is for a
caller who knows how far each input can be wrong. For each function that takes numbers, a second method with the same
name takes one `Measured(value, standardDeviation)` for each input, in the order of the plain call. `Measured.Exact(x)`
is an input with no uncertainty. The result has `Value` (the same bits as the plain call), `StdDev`, `Gradient` and
`Warnings`. A function with more than one output gives an array of results.

```csharp
using RiceMath.FluidNetwork;

// plain call
double re = FluidNetwork.Reynolds(0.01, 0.1, 1e-6);
Console.WriteLine($"plain {re:F3}");

// uncertain call: flow, diameter and viscosity, each with a standard deviation
Uncertain u = FluidNetwork.Reynolds(new Measured(0.01, 1e-4), new Measured(0.1, 1e-3), new Measured(1e-6, 1e-8));
Console.WriteLine($"uncertain {u.Value:F3} +/- {u.StdDev:F3}");

// a diameter within 2 standard deviations of its limit gives the result and a warning
Uncertain near = FluidNetwork.Reynolds(new Measured(0.01, 1e-4), new Measured(0.1, 0.06), new Measured(1e-6, 1e-8));
Console.WriteLine($"near {near.Warnings[0]}");
```

Output:

```text
plain 127323.954
uncertain 127323.954 +/- 2205.316
near near_limit: diameter
```

A warning is not a failure: you get the full result, and `ToString()` shows the warning. A `StdDev` that is negative,
infinite or NaN throws `FluidNetworkException` with kind `InvalidStdDev`. An output that is unavailable has
`IsAvailable` false; to read its `Value` throws `FluidNetworkException` with kind `UnavailableOutput` and the reason.
For linked inputs use the method with the ending `Propagate`, for example `ReynoldsPropagate(values, stdDevs, corr)`.
It takes spans and a row-by-row correlation matrix (empty for independent inputs). The plain calls with `double` and
`float` arguments do not change. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

## Functions that cannot be called

These functions of the C library have no C# method in this release. Each line gives the reason.

- `check_slices`: it needs a network table and a scratch buffer of a size that the C library does not give
- `gga_solve`: it needs a network table, a callback and a scratch buffer of a size that the C library does not give
- `inp_read`: it fills caller tables with a scratch buffer of a size that the C library does not give
- `inp_convert_si`: it changes caller tables with a scratch buffer of a size that the C library does not give
- `inp_write`: it reads caller tables with a scratch buffer of a size that the C library does not give
- `eps_run`: it needs a model with nested tables and a scratch buffer of a size that the C library does not give
- `eps_run_curve_euler`: it needs a model with nested tables, tank curves and a scratch buffer of a size that the C library does not give
- `eps_run_curve_trap`: it needs a model with nested tables, tank curves and a scratch buffer of a size that the C library does not give
- `sparse_pcg_solve`: it needs sparse tables and a scratch buffer of a size that the C library does not give
- `error_kind`: it works on a C status code; C# gives the error kind as an enum
- `error_kind_name`: it works on a C status code; C# gives the error kind as an enum
- `version`: C# gives the version text of the library as the property `FluidNetwork.Version`

## Release notes

The newest entry is first.

- First C# release: the pipe loss, pump, demand, tank, water quality and input text functions with flat arguments.

## Help

To report a fault or ask a question, open an issue: [issues page](https://github.com/ricemath/ricemath-fluid-network/issues).
More C# pages: [csharp](https://github.com/ricemath/ricemath-fluid-network/tree/main/csharp).

The measured tank fill and event forms are available in Rust. Their bindings come with a separate language task.
Not in this language: tank_fill_time_u, tank_event_time_lin_u, event_step_u

## Technical notes

Run `nice -n 10 tools/gate.sh` from the repository. Its C# steps run `bash csharp/pack.sh`, which packs `RiceMath.FluidNetwork`, checks the package and replays the fixtures from a local package folder. The same script runs in the workflow `.github/workflows/nuget.yml`, which uploads the artifact `nuget-package` and publishes nothing. The other C# steps build with `dotnet build` and no package source, run `dotnet format --verify-no-changes --no-restore`, and run the console tests in `csharp/tests/`. The tests check header coverage, replay the repository test data, errors and 4 threads. Build output goes under `target/csharp/`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
