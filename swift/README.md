# ricemath-fluid-network for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. This package lets a Swift 6 program on Linux call the library. It is a thin layer over the C library of this project.

## Install

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release. The package is not on a package index. Build the C library with cargo, then use the `swift/` folder as a path dependency. Run these commands in a copy of the repository:

```sh
cargo build --release -p ricemath-fluid-network-capi
```

In the `Package.swift` of your program, add the folder `swift/` of the copy as a dependency:

```text
dependencies: [.package(path: "<path of the copy>/swift")],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathFluidNetwork", package: "swift")]
    ),
]
```

Then build your program. Tell the linker where the C library is, and write the same folder as the run path:

```sh
swift build -Xlinker -L -Xlinker <path of the copy>/target/release -Xlinker -rpath -Xlinker <path of the copy>/target/release
```

The C library file is `libricemath_fluid_network_capi.so`.

## Quick start

This program gets the loss of a pipe. Then it calls a function with a value and its standard deviation. Last, it shows an error.

```swift
import Foundation
import RiceMathFluidNetwork

// Flow 0.3 m^3/s, length 1000 m, diameter 0.3 m, Hazen-Williams coefficient 130.
let loss = try hazenWilliamsLoss(0.3, 1000.0, 0.3, 130.0)
print(String(format: "loss %.6f m, slope %.6f", loss[0], loss[1]))

// A value with a standard deviation gives a result with a standard deviation and a note.
let re = try reynolds(
    Measured(value: 0.1, stdDev: 0.005), Measured(value: 0.2, stdDev: 0.001),
    Measured(value: 1e-6, stdDev: 1e-8))
print(String(format: "Reynolds %.1f +/- %.1f, note %d", re.value, re.stdDev, re.note))

do {
    _ = try workLen(Int.max, Int.max)
} catch let error as FluidNetworkError {
    print("rejected: \(error.kind)")
}
```

Output:

```text
loss 49.197497 m, slope 303.688255
Reynolds 636619.8 +/- 32617.1, note 0
rejected: invalidInput
```

## Errors

A call that the library rejects throws `FluidNetworkError`. Read these parts of it:

- `kind` is the error kind, an `ErrorKind`: `invalidInput`, `singular`, `noConvergence`, `noValue`, `parse`, `nullPointer`, `panic` or `unknownError`.
- `argumentPosition` is the place of the faulty argument, counted from 1, or 0.
- `expected`, `found` and `index` are counts. `expectedValue` and `foundValue` are values. Each is `nil` when the library gives none.
- `field` and `reason` are text.

An array with the wrong length throws the same error, with the kind `invalidInput`. The program goes on after the error.

## A result with a standard deviation and a note

Each function has a form for `Double` and a form for `Float`. A function with no real argument has a second function with the suffix `F32` for single precision.

A function with a `Measured` argument takes a value and a standard deviation for each input: `Measured(value: 0.1, stdDev: 0.005)`. For single precision, use `MeasuredF32`. It gives an `Uncertain`: the `value`, the `stdDev` and a `note`. A function with two results gives `Uncertain2`, with `first` and `second`. A function with three results gives `Uncertain3`.

Read the `note` after each call. The value 0 means that there is nothing to report. The value 1 means that an input is near a limit of the method. The value 2 means that the result is not available, and then `value` and `stdDev` are not numbers. `noteText` gives the note as text.

A function with the suffix `Propagate` takes arrays: `values`, `stdDevs` and, if the inputs depend on each other, `corr`. This is a matrix of correlations, row by row. It gives a `Propagation` with `values`, `stdDevs`, `notes` and, when you set `withGradient`, a `gradient`.


<!-- functions:begin (written by tools/gen_swift.py) -->
## Functions

| Function | Forms | Inputs with units | Result with unit |
| --- | --- | --- | --- |
| `emitterFlow` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured | `coefficient` flow in m^3/s at 1 m of pressure head; `exponent` power of the pressure, no unit; `pressure` pressure head in m | A pair `[q, dq/dp]`: the flow in m^3/s and its slope |
| `pressureDemand` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured | `required` full demand in m^3/s; `pMin` pressure head in m at or below which the flow is 0; `pRequired` pressure head in m at or above which the flow is the full demand; `pressure` the pressure head in m; `exponent` power for the range between the two limits, no unit | A pair `[q, dq/dp]`: the flow in m^3/s and its slope |
| `reynolds` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured | `q` flow in m^3/s; `diameter` inside diameter in m; `viscosity` kinematic viscosity of the water in m^2/s | The Reynolds number, no unit |
| `darcyFrictionFactor` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured | `re` Reynolds number, no unit; `relRoughness` wall roughness divided by diameter, no unit | The Darcy friction factor, no unit |
| `darcyWeisbachLoss` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured | `q` flow in m^3/s; `length` pipe length in m; `diameter` inside diameter in m; `roughness` wall roughness in m; `viscosity` kinematic viscosity in m^2/s | A pair `[h, dh/dq]`: the head loss in m and its slope |
| `colebrookFrictionFactor` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured |  |  |
| `churchillFrictionFactor` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured |  |  |
| `haalandFrictionFactor` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured |  |  |
| `hazenWilliamsResistance` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured | `length` pipe length in m; `diameter` inside diameter in m; `c` Hazen-Williams roughness number, no unit | The resistance `r`, so that the loss is `r` times the flow to a power |
| `hazenWilliamsLoss` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured | `q` flow in m^3/s; `length` pipe length in m; `diameter` inside diameter in m; `c` Hazen-Williams roughness number, no unit | A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope (never below 0) |
| `workLen` | Double, Float | `junctions` the number of junctions; `pipes` the number of pipes | The length of the work buffer, as a count of values |
| `flowUnitFactor` | Double, Float | `units` the flow unit that `inp_read` returned (for example gallons per minute or litres per second) | The factor |
| `manningLoss` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured | `q` flow in m^3/s; `length` pipe length in m; `diameter` inside diameter in m; `n` Manning roughness in s/m^(1/3) | A pair `[h, dh/dq]`: the head loss in m and its slope |
| `minorLoss` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured | `q` flow in m^3/s; `diameter` inside diameter in m; `k` loss coefficient of the fitting, no unit | A pair `[h, dh/dq]`: the head loss in m and its slope |
| `pumpCurveOnePoint` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured | `flow` design flow in m^3/s; `head` design head in m | The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2) |
| `pumpCurveThreePoints` | Double, Float | `points` three pairs `[flow, head]` | The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent |
| `pumpGain` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured | `curve` `[h0, r, c]` from a curve function; `speed` speed as a ratio of the full speed (1 is full speed), no unit; `q` flow in m^3/s | A pair `[h, dh/dq]`: the head gain in m and its slope (never above 0) |
| `pumpFlowAtHead` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured |  |  |
| `tankArea` | Double, Float | `tank` the tank data | The area in m^2 |
| `tankVolume` | Double, Float | `tank` the tank data, as for `tank_area`; `level` water depth above the tank bottom in m | The volume in m^3 |
| `tankStep` | Double, Float | `tank` the tank data, as for `tank_area`; `level` the present depth in m; `inflow` net flow into the tank in m^3/s; `dt` time step in s | The new level in m |
| `patternFactor` | Double, Float | `factors` the pattern, one or more values with no unit; `step` the time that one value lasts, in s; `time` the time in s | The multiplier, no unit |
| `curveTankVolume` | Double, Float |  |  |
| `curveTankLevel` | Double, Float |  |  |
| `tankFillTime` | Double, Float |  |  |
| `curveTankFillTime` | Double, Float |  |  |
| `curveTankStep` | Double, Float |  |  |
| `bulkDecay` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured |  |  |
| `wallRateFirstOrder` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured |  |  |
| `nodeMix` | Double, Float |  |  |
| `pipeTravelTime` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured |  |  |
| `pipeStepOutletLag` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured |  |  |
| `tankCmixStep` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured |  |  |
| `tankFifoOutflow` | Double, Float |  |  |
| `tankLifoOutflow` | Double, Float |  |  |
| `tankEventTimeLin` | Double, Float |  |  |
| `curveTankEventTimeLin` | Double, Float |  |  |
| `eventStep` | Double, Float |  |  |
| `inpPatternRead` | Double, Float |  |  |
| `inpCurveRead` | Double, Float |  |  |
| `inpLengthFactor` | Double, Float |  |  |
| `inpDiameterFactor` | Double, Float |  |  |
| `hazenWilliamsLossRhw` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured |  |  |
| `darcyWeisbachLossCw` | Double, Float, array with standard deviations, Float array with standard deviations, Measured, Float Measured |  |  |
| `errorKind` | Double |  |  |
| `errorKindName` | Double |  |  |
| `version` | Double |  |  |
| `noteText` | Double |  |  |

### Each function in plain words

### work_len

**In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

Swift: `func workLen(_ junctions: Int, _ pipes: Int) throws -> Int`; `func workLenF32(_ junctions: Int, _ pipes: Int) throws -> Int`

### darcy_friction_factor

**In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

Swift: `func darcyFrictionFactor(_ re: Double, _ relRoughness: Double) throws -> Double`; `func darcyFrictionFactor(_ re: Float, _ relRoughness: Float) throws -> Float`; `func darcyFrictionFactorPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double>`; `func darcyFrictionFactorPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float>`; `func darcyFrictionFactor(_ re: Measured, _ relRoughness: Measured) throws -> Uncertain`; `func darcyFrictionFactor(_ re: MeasuredF32, _ relRoughness: MeasuredF32) throws -> UncertainF32`

### darcy_weisbach_loss

**In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

Swift: `func darcyWeisbachLoss(_ q: Double, _ length: Double, _ diameter: Double, _ roughness: Double, _ viscosity: Double) throws -> [Double]`; `func darcyWeisbachLoss(_ q: Float, _ length: Float, _ diameter: Float, _ roughness: Float, _ viscosity: Float) throws -> [Float]`; `func darcyWeisbachLossPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double>`; `func darcyWeisbachLossPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float>`; `func darcyWeisbachLoss(_ q: Measured, _ length: Measured, _ diameter: Measured, _ roughness: Measured, _ viscosity: Measured) throws -> Uncertain2`; `func darcyWeisbachLoss(_ q: MeasuredF32, _ length: MeasuredF32, _ diameter: MeasuredF32, _ roughness: MeasuredF32, _ viscosity: MeasuredF32) throws -> Uncertain2F32`

### reynolds

**In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

Swift: `func reynolds(_ q: Double, _ diameter: Double, _ viscosity: Double) throws -> Double`; `func reynolds(_ q: Float, _ diameter: Float, _ viscosity: Float) throws -> Float`; `func reynoldsPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double>`; `func reynoldsPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float>`; `func reynolds(_ q: Measured, _ diameter: Measured, _ viscosity: Measured) throws -> Uncertain`; `func reynolds(_ q: MeasuredF32, _ diameter: MeasuredF32, _ viscosity: MeasuredF32) throws -> UncertainF32`

### emitter_flow

**In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

Swift: `func emitterFlow(_ coefficient: Double, _ exponent: Double, _ pressure: Double) throws -> [Double]`; `func emitterFlow(_ coefficient: Float, _ exponent: Float, _ pressure: Float) throws -> [Float]`; `func emitterFlowPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double>`; `func emitterFlowPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float>`; `func emitterFlow(_ coefficient: Measured, _ exponent: Measured, _ pressure: Measured) throws -> Uncertain2`; `func emitterFlow(_ coefficient: MeasuredF32, _ exponent: MeasuredF32, _ pressure: MeasuredF32) throws -> Uncertain2F32`

### pressure_demand

**In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

Swift: `func pressureDemand(_ required: Double, _ pMin: Double, _ pRequired: Double, _ pressure: Double, _ exponent: Double) throws -> [Double]`; `func pressureDemand(_ required: Float, _ pMin: Float, _ pRequired: Float, _ pressure: Float, _ exponent: Float) throws -> [Float]`; `func pressureDemandPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double>`; `func pressureDemandPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float>`; `func pressureDemand(_ required: Measured, _ pMin: Measured, _ pRequired: Measured, _ pressure: Measured, _ exponent: Measured) throws -> Uncertain2`; `func pressureDemand(_ required: MeasuredF32, _ pMin: MeasuredF32, _ pRequired: MeasuredF32, _ pressure: MeasuredF32, _ exponent: MeasuredF32) throws -> Uncertain2F32`

### hazen_williams_loss

**In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

Swift: `func hazenWilliamsLoss(_ q: Double, _ length: Double, _ diameter: Double, _ c: Double) throws -> [Double]`; `func hazenWilliamsLoss(_ q: Float, _ length: Float, _ diameter: Float, _ c: Float) throws -> [Float]`; `func hazenWilliamsLossPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double>`; `func hazenWilliamsLossPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float>`; `func hazenWilliamsLoss(_ q: Measured, _ length: Measured, _ diameter: Measured, _ c: Measured) throws -> Uncertain2`; `func hazenWilliamsLoss(_ q: MeasuredF32, _ length: MeasuredF32, _ diameter: MeasuredF32, _ c: MeasuredF32) throws -> Uncertain2F32`

### hazen_williams_resistance

**In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

Swift: `func hazenWilliamsResistance(_ length: Double, _ diameter: Double, _ c: Double) throws -> Double`; `func hazenWilliamsResistance(_ length: Float, _ diameter: Float, _ c: Float) throws -> Float`; `func hazenWilliamsResistancePropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double>`; `func hazenWilliamsResistancePropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float>`; `func hazenWilliamsResistance(_ length: Measured, _ diameter: Measured, _ c: Measured) throws -> Uncertain`; `func hazenWilliamsResistance(_ length: MeasuredF32, _ diameter: MeasuredF32, _ c: MeasuredF32) throws -> UncertainF32`

### flow_unit_factor

**In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

Swift: `func flowUnitFactor(_ units: Int32) throws -> Double`; `func flowUnitFactorF32(_ units: Int32) throws -> Float`

### manning_loss

**In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

Swift: `func manningLoss(_ q: Double, _ length: Double, _ diameter: Double, _ n: Double) throws -> [Double]`; `func manningLoss(_ q: Float, _ length: Float, _ diameter: Float, _ n: Float) throws -> [Float]`; `func manningLossPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double>`; `func manningLossPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float>`; `func manningLoss(_ q: Measured, _ length: Measured, _ diameter: Measured, _ n: Measured) throws -> Uncertain2`; `func manningLoss(_ q: MeasuredF32, _ length: MeasuredF32, _ diameter: MeasuredF32, _ n: MeasuredF32) throws -> Uncertain2F32`

### minor_loss

**In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

Swift: `func minorLoss(_ q: Double, _ diameter: Double, _ k: Double) throws -> [Double]`; `func minorLoss(_ q: Float, _ diameter: Float, _ k: Float) throws -> [Float]`; `func minorLossPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double>`; `func minorLossPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float>`; `func minorLoss(_ q: Measured, _ diameter: Measured, _ k: Measured) throws -> Uncertain2`; `func minorLoss(_ q: MeasuredF32, _ diameter: MeasuredF32, _ k: MeasuredF32) throws -> Uncertain2F32`

### pump_curve_one_point

**In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

Swift: `func pumpCurveOnePoint(_ flow: Double, _ head: Double) throws -> [Double]`; `func pumpCurveOnePoint(_ flow: Float, _ head: Float) throws -> [Float]`; `func pumpCurveOnePointPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double>`; `func pumpCurveOnePointPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float>`; `func pumpCurveOnePoint(_ flow: Measured, _ head: Measured) throws -> Uncertain3`; `func pumpCurveOnePoint(_ flow: MeasuredF32, _ head: MeasuredF32) throws -> Uncertain3F32`

### pump_curve_three_points

**In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

Swift: `func pumpCurveThreePoints(_ points: [Double]) throws -> [Double]`; `func pumpCurveThreePoints(_ points: [Float]) throws -> [Float]`

### pump_gain

**In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

Swift: `func pumpGain(_ curve: [Double], _ speed: Double, _ q: Double) throws -> [Double]`; `func pumpGain(_ curve: [Float], _ speed: Float, _ q: Float) throws -> [Float]`; `func pumpGainPropagate(values: [Double], stdDevs: [Double], corr: [Double]? = nil, withGradient: Bool = false) throws -> Propagation<Double>`; `func pumpGainPropagate(values: [Float], stdDevs: [Float], corr: [Float]? = nil, withGradient: Bool = false) throws -> Propagation<Float>`; `func pumpGain(_ h0: Measured, _ r: Measured, _ c: Measured, _ speed: Measured, _ q: Measured) throws -> Uncertain2`; `func pumpGain(_ h0: MeasuredF32, _ r: MeasuredF32, _ c: MeasuredF32, _ speed: MeasuredF32, _ q: MeasuredF32) throws -> Uncertain2F32`

### pattern_factor

**In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

Swift: `func patternFactor(_ factors: [Double], _ step: Double, _ time: Double) throws -> Double`; `func patternFactor(_ factors: [Float], _ step: Float, _ time: Float) throws -> Float`

### tank_area

**In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

Swift: `func tankArea(_ tank: Tank) throws -> Double`; `func tankArea(_ tank: TankF32) throws -> Float`

### tank_step

**In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

Swift: `func tankStep(_ tank: Tank, _ level: Double, _ inflow: Double, _ dt: Double) throws -> Double`; `func tankStep(_ tank: TankF32, _ level: Float, _ inflow: Float, _ dt: Float) throws -> Float`

### tank_volume

**In plain words:** Tells you how much water a round tank holds at a given level.

Swift: `func tankVolume(_ tank: Tank, _ level: Double) throws -> Double`; `func tankVolume(_ tank: TankF32, _ level: Float) throws -> Float`

Not in this language: check_slices, batch_kernel, minor_loss_batch, reynolds_batch, eps_run, gga_solve, inp_counts, inp_read, pipe_loss, force_scalar_kernel.

## Functions that cannot be called

These functions of the C library have no Swift call in this release. Each line gives the reason.

- `rm_fluidnetwork_check_slices`: it takes the C type RmNetwork that this release does not wrap
- `rm_fluidnetwork_check_slices_f32`: it takes the C type RmNetwork_f32 that this release does not wrap
- `rm_fluidnetwork_ldlt_solve`: it changes the buffer a of the caller, which this release does not wrap
- `rm_fluidnetwork_ldlt_solve_f32`: it changes the buffer a of the caller, which this release does not wrap
- `rm_fluidnetwork_gga_solve`: it takes the C type RmNetwork that this release does not wrap
- `rm_fluidnetwork_gga_solve_f32`: it takes the C type RmNetwork_f32 that this release does not wrap
- `rm_fluidnetwork_inp_counts`: it returns the C type RmInpCounts that this release does not wrap
- `rm_fluidnetwork_inp_counts_f32`: it returns the C type RmInpCounts that this release does not wrap
- `rm_fluidnetwork_inp_read`: it takes the C type RmInpTables that this release does not wrap
- `rm_fluidnetwork_inp_read_f32`: it takes the C type RmInpTables_f32 that this release does not wrap
- `rm_fluidnetwork_pipe_loss`: it takes the C type RmLaw that this release does not wrap
- `rm_fluidnetwork_pipe_loss_f32`: it takes the C type RmLaw_f32 that this release does not wrap
- `rm_fluidnetwork_eps_run`: it takes the C type RmEpsModel that this release does not wrap
- `rm_fluidnetwork_eps_run_f32`: it takes the C type RmEpsModel_f32 that this release does not wrap
- `rm_fluidnetwork_eps_run_curve_euler`: it takes the C type RmEpsModel that this release does not wrap
- `rm_fluidnetwork_eps_run_curve_euler_f32`: it takes the C type RmEpsModel_f32 that this release does not wrap
- `rm_fluidnetwork_eps_run_curve_trap`: it takes the C type RmEpsModel that this release does not wrap
- `rm_fluidnetwork_eps_run_curve_trap_f32`: it takes the C type RmEpsModel_f32 that this release does not wrap
- `rm_fluidnetwork_controls_apply_time`: it changes the buffer links of the caller, which this release does not wrap
- `rm_fluidnetwork_controls_apply_time_f32`: it changes the buffer links of the caller, which this release does not wrap
- `rm_fluidnetwork_controls_apply_pressure`: it changes the buffer links of the caller, which this release does not wrap
- `rm_fluidnetwork_controls_apply_pressure_f32`: it changes the buffer links of the caller, which this release does not wrap
- `rm_fluidnetwork_controls_apply_rules`: it changes the buffer next of the caller, which this release does not wrap
- `rm_fluidnetwork_controls_apply_rules_f32`: it changes the buffer next of the caller, which this release does not wrap
- `rm_fluidnetwork_inp_pump_read`: it returns the C type RmInpPump that this release does not wrap
- `rm_fluidnetwork_inp_pump_read_f32`: it returns the C type RmInpPump_f32 that this release does not wrap
- `rm_fluidnetwork_inp_valve_read`: it returns the C type RmInpValve that this release does not wrap
- `rm_fluidnetwork_inp_valve_read_f32`: it returns the C type RmInpValve_f32 that this release does not wrap
- `rm_fluidnetwork_inp_times_read`: it returns the C type RmInpTimes that this release does not wrap
- `rm_fluidnetwork_inp_times_read_f32`: it returns the C type RmInpTimes_f32 that this release does not wrap
- `rm_fluidnetwork_inp_convert_si`: it takes the C type RmInpTables that this release does not wrap
- `rm_fluidnetwork_inp_convert_si_f32`: it takes the C type RmInpTables_f32 that this release does not wrap
- `rm_fluidnetwork_inp_write`: it takes the C type RmInpOptions that this release does not wrap
- `rm_fluidnetwork_inp_write_f32`: it takes the C type RmInpOptions that this release does not wrap
- `rm_fluidnetwork_sparse_pcg_solve`: it takes an array of the C type size_t that this release does not wrap
- `rm_fluidnetwork_sparse_pcg_solve_f32`: it takes an array of the C type size_t that this release does not wrap
- `rm_fluidnetwork_reynolds_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_reynolds_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_darcy_friction_factor_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_darcy_friction_factor_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_darcy_weisbach_loss_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_darcy_weisbach_loss_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_colebrook_friction_factor_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_colebrook_friction_factor_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_churchill_friction_factor_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_churchill_friction_factor_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_haaland_friction_factor_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_haaland_friction_factor_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_emitter_flow_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_emitter_flow_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_pressure_demand_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_pressure_demand_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_hazen_williams_resistance_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_hazen_williams_resistance_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_hazen_williams_loss_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_hazen_williams_loss_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_hazen_williams_loss_rhw_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_hazen_williams_loss_rhw_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_darcy_weisbach_loss_cw_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_darcy_weisbach_loss_cw_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_manning_loss_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_manning_loss_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_minor_loss_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_minor_loss_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_pump_curve_one_point_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_pump_curve_one_point_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_bulk_decay_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_bulk_decay_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_wall_rate_first_order_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_wall_rate_first_order_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_pipe_step_outlet_lag_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_pipe_step_outlet_lag_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_pipe_travel_time_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_pipe_travel_time_i64`: the forms of this language come with its own task
- `rm_fluidnetwork_tank_cmix_step_ratio`: the forms of this language come with its own task
- `rm_fluidnetwork_tank_cmix_step_i64`: the forms of this language come with its own task

<!-- functions:end -->

## Release notes

Version 0.1.2 (first release of the Swift package):

- Swift 6 on Linux, over the C library of this project.
- Calls with `Double` and `Float`, calls with a standard deviation, and calls with arrays of values and standard deviations.
- The parts for iPhone and Mac are not in this release.
- A list of the functions of the C library that have no Swift call is at the end of the function table.

The measured tank fill and event forms are available in Rust. Their bindings come with a separate language task.
Not in this language: tank_fill_time_u, tank_event_time_lin_u, event_step_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
