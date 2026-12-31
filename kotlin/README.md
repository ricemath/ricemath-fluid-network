# ricemath-fluid-network for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. Engineers use it to check a pipe plan before they build it. Developers use it to put these calculations in their own programs. In Java you call it as static methods of `com.ricemath.fluidnetwork.FluidNetwork`.

## Install

For the desktop and server JVM, you need Java 22 or later and the Kotlin compiler `kotlinc`. The package does not run on Android. It is a thin layer over the Java package of this library, and the Java package calls the C library through the Foreign Function and Memory API.

The package is not on a package index. Build it from the source folder. Run these commands in a copy of the repository:

```
cargo build --release -p ricemath-fluid-network-capi
javac --release 22 -d classes $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp classes -d kotlin-classes kotlin/src/main/kotlin/com/ricemath/fluidnetwork/kotlin/*.kt <your files>
java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-network.lib=<path of the copy>/target/release/libricemath_fluid_network_capi.so -cp classes:kotlin-classes:<kotlin-stdlib.jar> <your main class>
```

The system property `ricemath.fluid-network.lib` names the C library file. On macOS, the file ends in `.dylib`. On Windows, the file is `ricemath_fluid_network_capi.dll`. The file `kotlin-stdlib.jar` is in the `lib` folder of your Kotlin compiler.

## Quick start

This program gets the loss of a pipe, and then it shows an error. It uses named arguments.

```kotlin
import com.ricemath.fluidnetwork.FluidNetworkException
import com.ricemath.fluidnetwork.kotlin.hazenWilliamsLoss
import com.ricemath.fluidnetwork.kotlin.workLen

fun main() {
    // flow 0.3 m^3/s, length 1000 m, diameter 0.3 m, Hazen-Williams coefficient 130
    val loss = hazenWilliamsLoss(q = 0.3, length = 1000.0, diameter = 0.3, c = 130.0)
    println("loss %.6f m, slope %.6f".format(loss[0], loss[1]))
    try {
        workLen(junctions = Long.MAX_VALUE, pipes = Long.MAX_VALUE)
    } catch (error: FluidNetworkException) {
        println("rejected: " + error.kind())
    }
}
```

Output:

```text
loss 49.197497 m, slope 303.688255
rejected: INVALID_INPUT
```

## Errors

A call that the library rejects throws `FluidNetworkException`. It is an unchecked exception. Read these parts of it:

- `kind()` is the error kind as an `ErrorKind`: `INVALID_INPUT`, `SINGULAR`, `NO_CONVERGENCE`, `NO_VALUE`, `PARSE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `argumentPosition()` is the place of the faulty argument, counted from 1, or 0.
- `expected()`, `found()` and `index()` are counts, and `expectedValue()` and `foundValue()` are values. Each is empty when the library gives none.
- `field()` and `reason()` are text.

The program goes on after the exception.

Each function has a form for `Double` and, where the library has one, a form with `Float` arguments for single precision. A function with no real argument has a second function with the suffix `F32` for single precision. A function with a `Measured` argument has the same name as the plain function.

<!-- functions:begin (written by tools/gen_kotlin.py) -->
## Functions

| Function | Forms | Inputs with units | Result with unit |
| --- | --- | --- | --- |
| `version` | Double |  | the version |
| `reynolds` | Double, Float, Measured, array with standard deviations | `q` flow in m^3/s; `diameter` pipe diameter in m; `viscosity` kinematic viscosity in m^2/s | the Reynolds number |
| `darcyFrictionFactor` | Double, Float, Measured, array with standard deviations | `re` Reynolds number; `relRoughness` relative roughness | the friction factor |
| `churchillFrictionFactor` | Double, Float, Measured, array with standard deviations | `re` Reynolds number; `relRoughness` relative roughness | the friction factor |
| `haalandFrictionFactor` | Double, Float, Measured, array with standard deviations | `re` Reynolds number; `relRoughness` relative roughness | the friction factor |
| `hazenWilliamsResistance` | Double, Float, Measured, array with standard deviations | `length` pipe length in m; `diameter` pipe diameter in m; `c` Hazen-Williams coefficient | the resistance |
| `bulkDecay` | Double, Float, Measured, array with standard deviations | `c0` start concentration in mg/L; `k` rate in 1/s; `time` time in s | the concentration |
| `wallRateFirstOrder` | Double, Float, Measured, array with standard deviations | `kw` wall rate; `kf` mass transfer rate; `radius` pipe radius in m | the rate in 1/s |
| `pipeTravelTime` | Double, Float, Measured, array with standard deviations | `length` pipe length in m; `diameter` pipe diameter in m; `flow` flow in m^3/s | the time in s |
| `pipeStepOutletLag` | Double, Float, Measured, array with standard deviations | `cOld` old concentration; `cNew` new concentration; `k` rate in 1/s; `travelTime` travel time in s; `time` time in s | the outlet concentration |
| `tankCmixStep` | Double, Float, Measured, array with standard deviations | `volume` tank volume in m^3; `conc` tank concentration; `cIn` inflow concentration; `inflow` inflow in m^3/s; `outflow` outflow in m^3/s; `dt` step in s | the new concentration |
| `emitterFlow` | Double, Float, Measured, array with standard deviations | `coefficient` emitter coefficient; `exponent` emitter exponent; `pressure` pressure head in m | flow and derivative |
| `pressureDemand` | Double, Float, Measured, array with standard deviations | `required` required demand; `pMin` minimum pressure; `pRequired` required pressure; `pressure` pressure; `exponent` exponent | demand and derivative |
| `darcyWeisbachLoss` | Double, Float, Measured, array with standard deviations | `q` flow in m^3/s; `length` pipe length in m; `diameter` pipe diameter in m; `roughness` roughness in m; `viscosity` kinematic viscosity in m^2/s | loss in m and derivative |
| `colebrookFrictionFactor` | Double, Float, Measured, array with standard deviations | `re` Reynolds number; `relRoughness` relative roughness | factor and derivative |
| `hazenWilliamsLoss` | Double, Float, Measured, array with standard deviations | `q` flow in m^3/s; `length` pipe length in m; `diameter` pipe diameter in m; `c` Hazen-Williams coefficient | loss in m and derivative |
| `manningLoss` | Double, Float, Measured, array with standard deviations | `q` flow in m^3/s; `length` pipe length in m; `diameter` pipe diameter in m; `n` Manning coefficient | loss in m and derivative |
| `minorLoss` | Double, Float, Measured, array with standard deviations | `q` flow in m^3/s; `diameter` pipe diameter in m; `k` loss coefficient | loss in m and derivative |
| `hazenWilliamsLossRhw` | Double, Float, Measured, array with standard deviations | `q` flow in m^3/s; `length` pipe length in m; `diameter` pipe diameter in m; `c` Hazen-Williams coefficient | loss in m and derivative |
| `darcyWeisbachLossCw` | Double, Float, Measured, array with standard deviations | `q` flow in m^3/s; `length` pipe length in m; `diameter` pipe diameter in m; `roughness` roughness in m; `viscosity` kinematic viscosity in m^2/s | loss in m and derivative |
| `pumpCurveOnePoint` | Double, Float, Measured, array with standard deviations | `flow` flow in m^3/s; `head` head in m | the three curve values |
| `pumpCurveThreePoints` | Double, Float | `points` six values: flow and head of three points | the three curve values |
| `pumpGain` | Double, Float | `curve` the three curve values; `speed` relative speed; `q` flow in m^3/s | gain and derivative |
| `pumpFlowAtHead` | Double, Float | `curve` the three curve values; `speed` relative speed; `head` head in m | flow and derivative |
| `tankArea` | Double, Float | `tank` the tank | the area |
| `tankVolume` | Double, Float | `tank` the tank; `level` water level in m | the volume |
| `tankStep` | Double, Float | `tank` the tank; `level` water level in m; `inflow` inflow in m^3/s; `dt` step in s | the new level |
| `tankFillTime` | Double, Float | `tank` the tank; `level` water level in m; `inflow` inflow in m^3/s | the time |
| `tankEventTimeLin` | Double, Float | `tank` the tank; `level` water level in m; `target` target level in m; `inflow` inflow in m^3/s | the time, and 1 when an event exists, else 0 |
| `patternFactor` | Double, Float | `factors` the pattern multipliers; `step` pattern step in s; `time` time in s | the factor |
| `curveTankVolume` | Double, Float | `curve` level and volume pairs, flat; `level` water level in m | the volume |
| `curveTankLevel` | Double, Float | `curve` level and volume pairs, flat; `volume` volume in m^3 | the level |
| `curveTankFillTime` | Double, Float | `curve` level and volume pairs, flat; `level` water level in m; `inflow` inflow in m^3/s | the time |
| `curveTankStep` | Double, Float | `curve` level and volume pairs, flat; `level` water level in m; `inflow` inflow in m^3/s; `dt` step in s | the new level |
| `curveTankEventTimeLin` | Double, Float | `curve` level and volume pairs, flat; `level` water level in m; `target` target level in m; `inflow` inflow in m^3/s | the time, and 1 when an event exists, else 0 |
| `eventStep` | Double, Float | `dt` step in s; `event` time to the event in s; `hasEvent` true when the event exists | the step |
| `nodeMix` | Double, Float | `flows` flows; `concs` concentrations, as many as flows | the concentration |
| `tankFifoOutflow` | Double, Float | `volumes` layer volumes; `concs` layer concentrations, as many as volumes; `outVolume` outflow volume | the concentration |
| `tankLifoOutflow` | Double, Float | `volumes` layer volumes; `concs` layer concentrations, as many as volumes; `outVolume` outflow volume | the concentration |
| `workLen` | Double, Float | `junctions` junction count; `pipes` pipe count | the length |
| `flowUnitFactor` | Double, Float | `units` flow unit code | the factor |
| `inpLengthFactor` | Double, Float | `units` flow unit code | the factor |
| `inpDiameterFactor` | Double, Float | `units` flow unit code | the factor |
| `inpCounts` | Double, Float | `text` the input text | the counts |
| `inpTimesRead` | Double, Float | `text` the input text | the times |
| `inpPatternRead` | Double, Float | `text` the input text; `id` the pattern id; `capacity` the most values to read | the multipliers |
| `inpCurveRead` | Double, Float | `text` the input text; `id` the curve id; `capacity` the most points to read | the points as a flat array of x and y pairs |
| `inpPumpRead` | Double, Float | `text` the input text; `index` the pump index, from 0 | the pump, or empty when the section has no such pump |
| `inpValveRead` | Double, Float | `text` the input text; `index` the valve index, from 0 | the valve, or empty when the section has no such valve |
| `controlsApplyTime` | Double, Float | `elevations` junction elevations; `fixed` fixed heads; `simple` simple controls, flat; `rules` rules, flat; `previous` the previous time, used when `hasPrevious` is true; `hasPrevious` true when `previous` is given; `time` the time in s; `links` the open and setting pairs, changed in place | true when a link changed |
| `controlsApplyPressure` | Double, Float | `elevations` junction elevations; `fixed` fixed heads; `simple` simple controls, flat; `rules` rules, flat; `heads` junction heads; `links` the open and setting pairs, changed in place | true when a link changed |
| `controlsApplyRules` | Double, Float | `elevations` junction elevations; `fixed` fixed heads; `simple` simple controls, flat; `rules` rules, flat; `heads` junction heads; `time` the time in s; `links` the present open and setting pairs; `next` receives the new open and setting pairs; same length as `links` | true when a link changed |
| `pipeLoss` | Double, Float | `law` the loss law; `pipe` the pipe; `q` flow in m^3/s | loss in m and derivative |
| `sparsePcgSolve` | Double, Float | `rowPtr` the row pointers, one more than the rows; `col` the column of each value; `val` the values; `b` the right side; `tol` the tolerance; `maxIter` the most iterations | the solution and the iteration count |

### Each function in plain words

### work_len

**In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

Kotlin: `fun workLen(junctions: Long, pipes: Long): Long`; `fun workLenF32(junctions: Long, pipes: Long): Long`

### darcy_friction_factor

**In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

Kotlin: `fun darcyFrictionFactor(re: Double, relRoughness: Double): Double`; `fun darcyFrictionFactor(re: Float, relRoughness: Float): Float`; `fun darcyFrictionFactor(re: Measured, relRoughness: Measured): Uncertain`; `fun darcyFrictionFactorPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain>`

### darcy_weisbach_loss

**In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

Kotlin: `fun darcyWeisbachLoss(q: Double, length: Double, diameter: Double, roughness: Double, viscosity: Double): DoubleArray`; `fun darcyWeisbachLoss(q: Float, length: Float, diameter: Float, roughness: Float, viscosity: Float): FloatArray`; `fun darcyWeisbachLoss(q: Measured, length: Measured, diameter: Measured, roughness: Measured, viscosity: Measured): Array<Uncertain>`; `fun darcyWeisbachLossPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain>`

### reynolds

**In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

Kotlin: `fun reynolds(q: Double, diameter: Double, viscosity: Double): Double`; `fun reynolds(q: Float, diameter: Float, viscosity: Float): Float`; `fun reynolds(q: Measured, diameter: Measured, viscosity: Measured): Uncertain`; `fun reynoldsPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain>`

### emitter_flow

**In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

Kotlin: `fun emitterFlow(coefficient: Double, exponent: Double, pressure: Double): DoubleArray`; `fun emitterFlow(coefficient: Float, exponent: Float, pressure: Float): FloatArray`; `fun emitterFlow(coefficient: Measured, exponent: Measured, pressure: Measured): Array<Uncertain>`; `fun emitterFlowPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain>`

### pressure_demand

**In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

Kotlin: `fun pressureDemand(required: Double, pMin: Double, pRequired: Double, pressure: Double, exponent: Double): DoubleArray`; `fun pressureDemand(required: Float, pMin: Float, pRequired: Float, pressure: Float, exponent: Float): FloatArray`; `fun pressureDemand(required: Measured, pMin: Measured, pRequired: Measured, pressure: Measured, exponent: Measured): Array<Uncertain>`; `fun pressureDemandPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain>`

### hazen_williams_loss

**In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

Kotlin: `fun hazenWilliamsLoss(q: Double, length: Double, diameter: Double, c: Double): DoubleArray`; `fun hazenWilliamsLoss(q: Float, length: Float, diameter: Float, c: Float): FloatArray`; `fun hazenWilliamsLoss(q: Measured, length: Measured, diameter: Measured, c: Measured): Array<Uncertain>`; `fun hazenWilliamsLossPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain>`

### hazen_williams_resistance

**In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

Kotlin: `fun hazenWilliamsResistance(length: Double, diameter: Double, c: Double): Double`; `fun hazenWilliamsResistance(length: Float, diameter: Float, c: Float): Float`; `fun hazenWilliamsResistance(length: Measured, diameter: Measured, c: Measured): Uncertain`; `fun hazenWilliamsResistancePropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain>`

### flow_unit_factor

**In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

Kotlin: `fun flowUnitFactor(units: Int): Double`; `fun flowUnitFactorF32(units: Int): Float`

### inp_counts

**In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

Kotlin: `fun inpCounts(text: String): InpCounts`; `fun inpCountsF32(text: String): InpCounts`

### pipe_loss

**In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

Kotlin: `fun pipeLoss(law: Law, pipe: Pipe, q: Double): DoubleArray`; `fun pipeLoss(law: Law, pipe: Pipe, q: Float): FloatArray`

### manning_loss

**In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

Kotlin: `fun manningLoss(q: Double, length: Double, diameter: Double, n: Double): DoubleArray`; `fun manningLoss(q: Float, length: Float, diameter: Float, n: Float): FloatArray`; `fun manningLoss(q: Measured, length: Measured, diameter: Measured, n: Measured): Array<Uncertain>`; `fun manningLossPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain>`

### minor_loss

**In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

Kotlin: `fun minorLoss(q: Double, diameter: Double, k: Double): DoubleArray`; `fun minorLoss(q: Float, diameter: Float, k: Float): FloatArray`; `fun minorLoss(q: Measured, diameter: Measured, k: Measured): Array<Uncertain>`; `fun minorLossPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain>`

### pump_curve_one_point

**In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

Kotlin: `fun pumpCurveOnePoint(flow: Double, head: Double): DoubleArray`; `fun pumpCurveOnePoint(flow: Float, head: Float): FloatArray`; `fun pumpCurveOnePoint(flow: Measured, head: Measured): Array<Uncertain>`; `fun pumpCurveOnePointPropagate(values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain>`

### pump_curve_three_points

**In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

Kotlin: `fun pumpCurveThreePoints(points: DoubleArray): DoubleArray`; `fun pumpCurveThreePoints(points: FloatArray): FloatArray`

### pump_gain

**In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

Kotlin: `fun pumpGain(curve: DoubleArray, speed: Double, q: Double): DoubleArray`; `fun pumpGain(curve: FloatArray, speed: Float, q: Float): FloatArray`

### pattern_factor

**In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

Kotlin: `fun patternFactor(factors: DoubleArray, step: Double, time: Double): Double`; `fun patternFactor(factors: FloatArray, step: Float, time: Float): Float`

### tank_area

**In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

Kotlin: `fun tankArea(tank: Tank): Double`; `fun tankAreaF32(tank: Tank): Float`

### tank_step

**In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

Kotlin: `fun tankStep(tank: Tank, level: Double, inflow: Double, dt: Double): Double`; `fun tankStep(tank: Tank, level: Float, inflow: Float, dt: Float): Float`

### tank_volume

**In plain words:** Tells you how much water a round tank holds at a given level.

Kotlin: `fun tankVolume(tank: Tank, level: Double): Double`; `fun tankVolume(tank: Tank, level: Float): Float`

Not in this language: check_slices, batch_kernel, minor_loss_batch, reynolds_batch, eps_run, gga_solve, inp_read, force_scalar_kernel.

## Functions that cannot be called

These functions of the C library have no Kotlin call in this release. Each line gives the reason.

- `rm_fluidnetwork_check_slices`: it needs a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_check_slices_f32`: it needs a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_ldlt_solve`: it needs a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_ldlt_solve_f32`: it needs a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_gga_solve`: it needs a network table and a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_gga_solve_f32`: it needs a network table and a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_inp_read`: it fills caller tables with a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_inp_read_f32`: it fills caller tables with a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_eps_run`: it needs a model with nested tables and a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_eps_run_f32`: it needs a model with nested tables and a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_eps_run_curve_euler`: it needs a model with nested tables, tank curves and a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_eps_run_curve_euler_f32`: it needs a model with nested tables, tank curves and a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_eps_run_curve_trap`: it needs a model with nested tables, tank curves and a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_eps_run_curve_trap_f32`: it needs a model with nested tables, tank curves and a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_inp_convert_si`: it changes caller tables with a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_inp_convert_si_f32`: it changes caller tables with a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_inp_write`: it reads caller tables with a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_inp_write_f32`: it reads caller tables with a scratch buffer of a size that the C library does not give
- `rm_fluidnetwork_error_kind`: it works on a C status code; Java gives the error kind as an enum
- `rm_fluidnetwork_error_kind_name`: it works on a C status code; Java gives the error kind as an enum
- `rm_fluid_network_note_text`: it turns a C note code into text; the Kotlin result has the warnings as objects
- `rm_fluidnetwork_reynolds_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_darcy_friction_factor_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_colebrook_friction_factor_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_churchill_friction_factor_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_haaland_friction_factor_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_darcy_weisbach_loss_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_emitter_flow_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_pressure_demand_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_hazen_williams_resistance_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_hazen_williams_loss_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_manning_loss_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_minor_loss_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_pump_curve_one_point_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_pump_gain_propagate`: the Java package has no call with standard deviations for a pump curve in an array
- `rm_fluidnetwork_pump_gain_propagate_f32`: the Java package has no call with standard deviations for a pump curve in an array
- `rm_fluidnetwork_pump_flow_at_head_propagate`: the Java package has no call with standard deviations for a pump curve in an array
- `rm_fluidnetwork_pump_flow_at_head_propagate_f32`: the Java package has no call with standard deviations for a pump curve in an array
- `rm_fluidnetwork_bulk_decay_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_wall_rate_first_order_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_pipe_travel_time_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_pipe_step_outlet_lag_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_tank_cmix_step_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_hazen_williams_loss_rhw_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluidnetwork_darcy_weisbach_loss_cw_propagate_f32`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_reynolds_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_darcy_friction_factor_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_colebrook_friction_factor_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_churchill_friction_factor_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_haaland_friction_factor_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_darcy_weisbach_loss_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_emitter_flow_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_pressure_demand_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_hazen_williams_resistance_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_hazen_williams_loss_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_manning_loss_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_minor_loss_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_pump_curve_one_point_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_pump_gain_u`: the Java package has no call with standard deviations for a pump curve in an array
- `rm_fluid_network_pump_gain_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_pump_flow_at_head_u`: the Java package has no call with standard deviations for a pump curve in an array
- `rm_fluid_network_pump_flow_at_head_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_bulk_decay_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_wall_rate_first_order_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_pipe_travel_time_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_pipe_step_outlet_lag_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_tank_cmix_step_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_hazen_williams_loss_rhw_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
- `rm_fluid_network_darcy_weisbach_loss_cw_f32_u`: the Java package has no single precision form of the call with standard deviations; use the Double form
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

## Numbers with a standard deviation

A caller who knows the standard deviation of each input can pass one `Measured` for each input, in the same order as the plain call. The function has the same name. It gives an `Uncertain` with the value, the standard deviation, the gradient and the warnings. Read the value with `value()` and the standard deviation with `stdDev()`. When the value plus or minus 2 standard deviations of an input leaves its range, you get the full result and a warning with the kind `near_limit` and the name of the input; read it with `warnings()`. When an output has no standard deviation, `isAvailable()` is false and `reason()` says why. Reading `value()` of such a result throws `FluidNetworkException` with the kind `UNAVAILABLE_OUTPUT`.

The guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md) has a worked example, warnings, unavailable outputs and the meaning of the standard deviation.

## Release notes

The newest entry is first.

- First Kotlin release: a layer over the Java package with named arguments, one function for each Java method, and a list of the C functions that the package does not have.

## Help

To report a fault or ask a question, open an issue: [issues page](https://github.com/ricemath/ricemath-fluid-network/issues).

The measured tank fill and event forms are available in Rust. Their bindings come with a separate language task.
Not in this language: tank_fill_time_u, tank_event_time_lin_u, event_step_u

## Technical notes

Run `bash kotlin/gate.sh` from the repository. It writes the wrapper files with `tools/gen_kotlin.py --check`, compiles the Java sources and the Kotlin sources with `-Werror`, runs the tests in `kotlin/src/test/kotlin/` (header coverage, replay of the repository test data, errors, and this page), and runs the example of this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
