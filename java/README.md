# ricemath-fluid-network for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. Engineers use it to check a pipe plan before they build it. Developers use it to put these calculations in their own programs. In Java you call it as static methods of `com.ricemath.fluidnetwork.FluidNetwork`.

## Install

You need Java 22 or later. The package calls the C library through the Foreign Function and Memory API. It has no other part and no third-party package.

Until then, build it from the source. Run these commands in a copy of the repository:

```
cargo build --release -p ricemath-fluid-network-capi
javac --release 22 -d classes $(find java/src/main/java -name '*.java')
jar --create --file ricemath-fluid-network.jar -C classes .
java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-network.lib=<path of the copy>/target/release/libricemath_fluid_network_capi.so -cp ricemath-fluid-network.jar:<your classes> <your main class>
```

The system property `ricemath.fluid-network.lib` names the C library file. On macOS, the file ends in `.dylib`. On Windows, the file is `ricemath_fluid_network_capi.dll`.

The package is not on Maven Central today. When the package is on Maven Central, this command installs it:

Add this dependency with Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-fluid-network</artifactId>
  <version>0.1.2</version>
</dependency>
```

Or with Gradle:

```groovy
implementation 'com.ricemath:ricemath-fluid-network:0.1.2'
```

The jar includes the C library for Linux (x86_64 and aarch64, glibc), macOS (x86_64 and aarch64),
and Windows (x86_64). No separate C installation is needed on these platforms. Windows ARM64 is
not included. Compile with `--release 22` and start with `--enable-native-access=ALL-UNNAMED`.

The loader checks the system property `ricemath.fluid-network.lib`, then the environment variable
`RICEMATH_FLUID_NETWORK_LIB`, then `native/<os>-<arch>/<file>` in the jar, then the system library
path. It extracts the bundled file into a private temporary directory and unloads and deletes it
when the process exits normally. Forced process termination can leave temporary files behind.
If the jar lacks a platform, the error names that platform and `ricemath.fluid-network.lib`, which
can point to a separately built C library.

The Maven Central workflow builds the same platforms as the C release workflow and replays the
assembled jar on each runner. Manual runs build and test only. A `v<version>` tag can publish from
the `maven-central` environment when `MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD`,
`MAVEN_GPG_PRIVATE_KEY` (armored signing key), and `MAVEN_GPG_PASSPHRASE` are configured.
An existing Central version is skipped. Source and javadoc jars accompany the library jar.

## Quick start

This program gets the loss of a pipe, and then it shows an error.

```java
import com.ricemath.fluidnetwork.FluidNetwork;
import com.ricemath.fluidnetwork.FluidNetworkException;

public final class Example {
    public static void main(String[] args) {
        // flow 0.3 m^3/s, length 1000 m, diameter 0.3 m, Hazen-Williams coefficient 130
        double[] loss = FluidNetwork.hazenWilliamsLoss(0.3, 1000.0, 0.3, 130.0);
        System.out.printf("loss %.6f m, slope %.6f%n", loss[0], loss[1]);
        try {
            FluidNetwork.workLen(Long.MAX_VALUE, Long.MAX_VALUE);
        } catch (FluidNetworkException error) {
            System.out.println("rejected: " + error.kind());
        }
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

The program goes on after the exception. An exception that your own callback throws is thrown again as it is.

## Functions

Each method has a form for `double` and, where the library has one, a form with `float` arguments for single precision. A method with no real argument has a second method with the suffix `F32` for single precision. A slice is a `double[]` or a `float[]`. A curve is a flat array of pairs. The units are SI: lengths and heads in m, flows in m^3/s and times in s. The methods are safe to call from more than one thread.

### work_len

**In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

Java: `long workLen(long junctions, long pipes)`

### darcy_friction_factor

**In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

Java: `double darcyFrictionFactor(double re, double relRoughness)`; `float darcyFrictionFactor(float re, float relRoughness)`

### darcy_weisbach_loss

**In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

Java: `double[] darcyWeisbachLoss(double q, double length, double diameter, double roughness, double viscosity)`; `float[] darcyWeisbachLoss(float q, float length, float diameter, float roughness, float viscosity)`

### reynolds

**In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

Java: `double reynolds(double q, double diameter, double viscosity)`; `float reynolds(float q, float diameter, float viscosity)`

### emitter_flow

**In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

Java: `double[] emitterFlow(double coefficient, double exponent, double pressure)`; `float[] emitterFlow(float coefficient, float exponent, float pressure)`

### pressure_demand

**In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

Java: `double[] pressureDemand(double required, double pMin, double pRequired, double pressure, double exponent)`; `float[] pressureDemand(float required, float pMin, float pRequired, float pressure, float exponent)`

### hazen_williams_loss

**In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

Java: `double[] hazenWilliamsLoss(double q, double length, double diameter, double c)`; `float[] hazenWilliamsLoss(float q, float length, float diameter, float c)`

### hazen_williams_resistance

**In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

Java: `double hazenWilliamsResistance(double length, double diameter, double c)`; `float hazenWilliamsResistance(float length, float diameter, float c)`

### flow_unit_factor

**In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

Java: `double flowUnitFactor(int units)`

### inp_counts

**In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

Java: `InpCounts inpCounts(String text)`

### pipe_loss

**In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

Java: `double[] pipeLoss(Law law, Pipe pipe, double q)`; `float[] pipeLoss(Law law, Pipe pipe, float q)`

### manning_loss

**In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

Java: `double[] manningLoss(double q, double length, double diameter, double n)`; `float[] manningLoss(float q, float length, float diameter, float n)`

### minor_loss

**In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

Java: `double[] minorLoss(double q, double diameter, double k)`; `float[] minorLoss(float q, float diameter, float k)`

### pump_curve_one_point

**In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

Java: `double[] pumpCurveOnePoint(double flow, double head)`; `float[] pumpCurveOnePoint(float flow, float head)`

### pump_curve_three_points

**In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

Java: `double[] pumpCurveThreePoints(double[] points)`; `float[] pumpCurveThreePoints(float[] points)`

### pump_gain

**In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

Java: `double[] pumpGain(double[] curve, double speed, double q)`; `float[] pumpGain(float[] curve, float speed, float q)`

### pattern_factor

**In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

Java: `double patternFactor(double[] factors, double step, double time)`; `float patternFactor(float[] factors, float step, float time)`

### tank_area

**In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

Java: `double tankArea(Tank tank)`

### tank_step

**In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

Java: `double tankStep(Tank tank, double level, double inflow, double dt)`; `float tankStep(Tank tank, float level, float inflow, float dt)`

### tank_volume

**In plain words:** Tells you how much water a round tank holds at a given level.

Java: `double tankVolume(Tank tank, double level)`; `float tankVolume(Tank tank, float level)`

### controls_apply_time

**In plain words:** Checks the simple controls and the rules at a time and changes the open state and settings of links.

Java: `boolean controlsApplyTime(double[] elevations, double[] fixed, double[] simple, double[] rules, double previous, boolean hasPrevious, double time, double[] links)`; the `float` form takes `float` arrays and values. `links` holds an open flag and a setting for each link and changes only when the call succeeds. The result is true when a link changed.

### controls_apply_pressure

**In plain words:** Checks the simple controls and the rules against junction heads and changes links.

Java: `boolean controlsApplyPressure(double[] elevations, double[] fixed, double[] simple, double[] rules, double[] heads, double[] links)`; the `float` form takes `float` arrays.

### controls_apply_rules

**In plain words:** Checks the rules against heads and time and changes links.

Java: `boolean controlsApplyRules(double[] elevations, double[] fixed, double[] simple, double[] rules, double[] heads, double time, double[] links, double[] next)`; the `float` form takes `float` arrays and values. `links` is read and `next` receives the new pairs.

### inp_pump_read

**In plain words:** Reads one pump of the PUMPS section of a network file.

Java: `Optional<InpPump> inpPumpRead(String text, long index)` and `inpPumpReadF32`. The result is empty when the section has no such pump. The text fields are copies.

### inp_valve_read

**In plain words:** Reads one valve of the VALVES section of a network file.

Java: `Optional<InpValve> inpValveRead(String text, long index)` and `inpValveReadF32`. The result is empty when the section has no such valve. The kind codes are 0 PRV, 1 PSV, 2 PBV, 3 FCV, 4 TCV and 5 GPV.

Not in this language: check_slices batch_kernel minor_loss_batch reynolds_batch eps_run eps_run_curve_euler eps_run_curve_trap gga_solve inp_read force_scalar_kernel

## Functions that cannot be called

These functions of the C library have no Java method in this release. Each line gives the reason.

- `check_slices`: it needs a scratch buffer of a size that the C library does not give
- `ldlt_solve`: it needs a scratch buffer of a size that the C library does not give
- `gga_solve`: it needs a network table and a scratch buffer of a size that the C library does not give
- `inp_read`: it fills caller tables with a scratch buffer of a size that the C library does not give
- `inp_convert_si`: it changes caller tables with a scratch buffer of a size that the C library does not give
- `inp_write`: it reads caller tables with a scratch buffer of a size that the C library does not give
- `eps_run`: it needs a model with nested tables and a scratch buffer of a size that the C library does not give
- `eps_run_curve_euler`: it needs a model with nested tables, tank curves and a scratch buffer of a size that the C library does not give
- `eps_run_curve_trap`: it needs a model with nested tables, tank curves and a scratch buffer of a size that the C library does not give
- `error_kind`: it works on a C status code; Java gives the error kind as an enum
- `error_kind_name`: it works on a C status code; Java gives the error kind as an enum

## Measured inputs

A caller who knows the standard deviation of each input can pass one `Measured` for each input, in the same order as the plain call. The method has the same name. It gives an `Uncertain` with the value, the standard deviation and the gradient. The plain calls do not change: their signatures, results and errors are the same as before. The measured inputs are independent of each other. `Measured.exact(x)` is a number with no deviation.

Both calls below use the same flow, diameter and viscosity. The first is the plain call. The second is the measured call.

```java
import com.ricemath.fluidnetwork.FluidNetwork;
import com.ricemath.fluidnetwork.Measured;
import com.ricemath.fluidnetwork.Uncertain;

public final class MeasuredExample {
    public static void main(String[] args) {
        double plain = FluidNetwork.reynolds(0.1, 0.2, 1e-6);
        Uncertain measured = FluidNetwork.reynolds(
                new Measured(0.1, 0.002), new Measured(0.2, 0.001), Measured.exact(1e-6));
        System.out.printf("plain %.6f%n", plain);
        System.out.printf("measured %.6f std_dev %.6f%n", measured.value(), measured.stdDev());
    }
}
```

Output:

```text
plain 636619.772368
measured 636619.772368 std_dev 13124.252824
```

The nominal value of the measured call has the same bits as the plain result. When the nominal value plus or minus 2 standard deviations of an input leaves its range, you get the full result and `warnings()` holds a `near_limit` warning that names the input. A point where the C function gives an error throws `FluidNetworkException` with the reason and the input or output. An output that is not available has `isAvailable()` false and a `reason()`. Every method with a core uncertainty form has this measured overload. The table of limits is in `docs/uncertainty-scope.md`.

The guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md) has a worked example, warnings, unavailable outputs and linked inputs.

## Release notes

The newest entry is first.

- Measured overloads that give an `Uncertain` result. Plain calls do not change.
- First Java release: the pipe loss, pump, demand, tank, water quality and input text functions with flat arguments.

## Help

To report a fault or ask a question, open an issue: [issues page](https://github.com/ricemath/ricemath-fluid-network/issues).
More Java pages: [java](https://github.com/ricemath/ricemath-fluid-network/tree/main/java).

## Technical notes

Run `nice -n 10 tools/gate.sh` from the repository. Its Java steps compile with `javac -Xlint:all -Werror`, run the test programs in `java/src/test/java/` (header coverage, replay of the repository test data, errors and 4 threads) and run `javadoc -Xdoclint:all`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
