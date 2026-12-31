# @ricemath/fluid-network, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. It gives heads, flows, losses and levels of a hydraulic model. It never says that a network is adequate.

The package is a JavaScript wrapper of a WebAssembly module. Every number comes from the packaged `.wasm` file. The wrapper computes nothing.

## Install

```sh
npm install @ricemath/fluid-network
```

- Use Node 22 or later, or a current browser.
- The package is an ES module only. Use `import`.
- The package has no dependencies.
- It runs on any platform that has Node or a browser. The `.wasm` file is the same everywhere.
- Import line: `import { load, FluidNetworkError, STATUS } from '@ricemath/fluid-network';`

## Quick start

The inputs are synthetic test numbers. Save the program as `example.mjs`. Run `node example.mjs`.

```js
import { load, FluidNetworkError } from '@ricemath/fluid-network';

// Without an argument, load() reads the .wasm file of the package.
const m = await load();

// Reynolds number: flow in m^3/s, diameter in m, kinematic viscosity in m^2/s.
console.log(m.f64.reynolds(0.1, 0.2, 1e-6));
// Output: 636619.7723675814

// Hazen-Williams head loss: flow in m^3/s, length in m, diameter in m, coefficient C.
const { loss, slope } = m.f64.hazenWilliamsLoss(0.1, 1000, 0.3, 130);
console.log(loss, slope);
// Output: 6.4325790348371665 119.12183397846603

// A failed call throws FluidNetworkError.
try {
  m.f64.reynolds(0.1, 0, 1e-6);
} catch (e) {
  if (!(e instanceof FluidNetworkError)) throw e;
  console.log(e.code, e.input);
  // Output: invalid_input diameter
}
```

In the browser:

`load()` finds the file `ricemath_fluid_network_wasm.wasm` next to `fluid-network.js`. In a browser,
it gets the file with `fetch`. Serve the two files from the same folder.

```js
import { load } from '@ricemath/fluid-network';

const m = await load();
console.log(m.version);
```

A bundler can move the `.wasm` file. Then get the file yourself and give it to `load`. The file is in
`node_modules/@ricemath/fluid-network/`. Replace the URL below with the URL of your copy.

```js
import { load } from '@ricemath/fluid-network';

const response = await fetch('/assets/ricemath_fluid_network_wasm.wasm');
const bytes = await response.arrayBuffer();

// Give the bytes.
const fromBytes = await load(bytes);

// Or give a compiled WebAssembly.Module.
const fromModule = await load(await WebAssembly.compile(bytes));
```

`load(bytes)` and `load(module)` read no file.

## Functions

The package exports `load`, `STATUS` and `FluidNetworkError`.

| Export | What it is |
|---|---|
| `load(source?, options?)` | Loads the module. It resolves to `version`, `exports`, `functionNames`, `f64` and `f32`. |
| `STATUS` | Frozen object with the error kinds. |
| `FluidNetworkError` | Error of a failed call. |

`source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`.
`options.hostCall(slot, x)` serves the callbacks of `ggaSolve`. Without it, the callback returns NaN.

`f64` and `f32` have the same members:

| Member | What it gives |
|---|---|
| `call(name, args)` | The result numbers of the function with the snake case name `name`. |
| `emitterFlow(coefficient, exponent, pressure)` | `{ flow, slope }` of an emitter. |
| `pressureDemand(required, p_min, p_required, pressure, exponent)` | `{ flow, slope }` of a pressure-driven demand. |
| `reynolds(q, diameter, viscosity)` | Reynolds number of a full pipe. |
| `darcyFrictionFactor(re, rel_roughness)` | Darcy friction factor. |
| `darcyWeisbachLoss(q, length, diameter, roughness, viscosity)` | `{ loss, slope }` by Darcy-Weisbach. |
| `colebrookFrictionFactor(re, rel_roughness)` | `{ factor, derivative }` by Colebrook. |
| `churchillFrictionFactor(re, rel_roughness)` | Friction factor by Churchill. |
| `haalandFrictionFactor(re, rel_roughness)` | Friction factor by Haaland. |
| `hazenWilliamsResistance(length, diameter, c)` | Hazen-Williams pipe resistance. |
| `hazenWilliamsLoss(q, length, diameter, c)` | `{ loss, slope }` by Hazen-Williams. |
| `workLen(junctions, pipes)` | Length of the solver work list. |
| `checkSlices(net, work, heads, flows)` | `{ values }`: checks the lengths of the lists. The result is empty. |
| `ldltSolve(a, b)` | `{ values }`: `a` then `b`, overwritten by the solution of a dense symmetric positive definite system. |
| `ggaSolve(net, slot, options, work, heads, flows)` | `{ values }`: heads, flows, iterations and change of a steady-state solve. |
| `inpCounts(text)` | `{ junctions, reservoirs, tanks, pipes }` of an EPANET input text. |
| `inpRead(text, nj, nr, nt, np)` | `{ values }`: tables, units and head loss method of an EPANET input text. |
| `flowUnitFactor(units)` | m^3/s for one flow unit of the input file. |
| `manningLoss(q, length, diameter, n)` | `{ loss, slope }` by Chezy-Manning. |
| `minorLoss(q, diameter, k)` | `{ loss, slope }` of a fitting. |
| `pipeLoss(law, pipe, q)` | `{ loss, slope }` of a pipe with its minor loss. |
| `pumpCurveOnePoint(flow, head)` | Pump curve `{ h0, r, c }` from one point. |
| `pumpCurveThreePoints(points)` | Pump curve `{ h0, r, c }` from three points `[q0, h0, q1, h1, q2, h2]`. |
| `pumpGain(curve, speed, q)` | `{ gain, slope }` of a pump. |
| `pumpFlowAtHead(curve, speed, head)` | `{ flow, derivative }` of a pump at a head. |
| `tankArea(tank)` | Area of a cylindrical tank. |
| `tankVolume(tank, level)` | Water volume of a cylindrical tank. |
| `tankStep(tank, level, inflow, dt)` | Tank level after one time step. |
| `patternFactor(factors, step, time)` | Demand multiplier of a repeating pattern. |
| `curveTankVolume(curve, level)` | Volume of a tank with a volume curve. |
| `curveTankLevel(curve, volume)` | Level of a tank with a volume curve. |
| `tankFillTime(tank, level, inflow)` | Fill time of a cylindrical tank. |
| `curveTankFillTime(curve, level, inflow)` | Fill time of a tank with a volume curve. |
| `curveTankStep(curve, level, inflow, dt)` | Level of a tank with a volume curve after one time step. |
| `epsRun(model, options, buffers, results)` | `{ values }`: heads, flows and levels of an extended-period run. |
| `epsRunCurveEuler(model, curves, options, buffers, results)` | `{ values }`: heads, flows and levels of an extended-period run with tank volume curves and Euler level steps. |
| `epsRunCurveTrap(model, curves, options, buffers, results)` | `{ values }`: the same run with trapezoidal level steps. |
| `controlsApplyTime(elevations, fixed, simple, rules, previous, hasPrevious, time, links)` | `{ values }`: the changed flag, then the open, setting pairs of every link, after the time controls. |
| `controlsApplyPressure(elevations, fixed, simple, rules, heads, links)` | `{ values }`: the changed flag, then the open, setting pairs of every link, after the pressure controls. |
| `controlsApplyRules(elevations, fixed, simple, rules, heads, time, links)` | `{ values }`: the changed flag, then the new open, setting pairs of every link, after the rules. |
| `bulkDecay(c0, k, time)` | Concentration after first-order bulk decay. |
| `wallRateFirstOrder(kw, kf, radius)` | First-order wall rate with mass transfer. |
| `nodeMix(flows, concs)` | Concentration after mixing at a node. |
| `pipeTravelTime(length, diameter, flow)` | Travel time through a pipe. |
| `pipeStepOutletLag(cOld, cNew, k, travelTime, time)` | Outlet concentration of a pipe after a step change, with decay. |
| `tankCmixStep(volume, conc, cIn, inflow, outflow, dt)` | Concentration of a complete-mix tank after one step. |
| `tankFifoOutflow(volumes, concs, outVolume)` | Outflow concentration of a first-in first-out tank. |
| `tankLifoOutflow(volumes, concs, outVolume)` | Outflow concentration of a last-in first-out tank. |
| `tankEventTimeLin(tank, level, target, inflow)` | Time inside a step at which a cylindrical tank reaches a level. |
| `curveTankEventTimeLin(curve, level, target, inflow)` | Time inside a step at which a curve tank reaches a level. |
| `eventStep(dt, event, hasEvent)` | Step length shortened by a tank event. |

An argument is a number, a `BigInt` for a wide integer, or a nested list of them.
Give a record as a list in this order:

- junction: `[elevation, demand]`
- fixed head: `[head]`
- tank: `[elevation, init_level, min_level, max_level, diameter]`
- pipe: `[start, end, length, diameter, roughness, minor_loss, open]` (`open` is 0 or 1)
- solver options: `[tolerance, max_iterations]`
- head loss law: `[kind, viscosity]` (`kind` is 0 Hazen-Williams, 1 Darcy-Weisbach, 2 Chezy-Manning)

A list that has a variable length starts with its element count or record count.
The last list of a call can have no count. The argument layout of each function is in the
[module table](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/wasm.md#module-abi).

The index below links each function to its section. The examples use test numbers. In each example, `m` is the result of `await load()`.

| Function | What it gives |
|---|---|
| [`hazenWilliamsResistance`](#hazenwilliamsresistance) | Gives one number that describes how much a pipe resists the flow. |
| [`hazenWilliamsLoss`](#hazenwilliamsloss) | Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. |
| [`reynolds`](#reynolds) | Tells you if the flow in a full pipe is smooth or turbulent. |
| [`darcyFrictionFactor`](#darcyfrictionfactor) | Tells you how much the pipe wall resists the flow. |
| [`darcyWeisbachLoss`](#darcyweisbachloss) | Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. |
| [`colebrookFrictionFactor`](#colebrookfrictionfactor) | Gives the friction factor of a pipe and its slope, from the Colebrook equation. |
| [`churchillFrictionFactor`](#churchillfrictionfactor) | Gives the friction factor of a pipe from the Churchill formula. |
| [`haalandFrictionFactor`](#haalandfrictionfactor) | Gives the friction factor of a pipe from the Haaland formula. |
| [`manningLoss`](#manningloss) | Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall. |
| [`minorLoss`](#minorloss) | Tells you how much head the water loses in a fitting, such as a bend or a valve. |
| [`pipeLoss`](#pipeloss) | Tells you the total head loss of one pipe, with its fittings, by the law that you choose. |
| [`pumpCurveOnePoint`](#pumpcurveonepoint) | Builds a pump curve from one design point. |
| [`pumpCurveThreePoints`](#pumpcurvethreepoints) | Builds a pump curve from three measured points. |
| [`pumpGain`](#pumpgain) | Tells you how much head a pump adds at a given flow and speed. |
| [`pumpFlowAtHead`](#pumpflowathead) | Gives the flow of a pump at a given head, and the slope. |
| [`emitterFlow`](#emitterflow) | Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. |
| [`pressureDemand`](#pressuredemand) | Tells you how much water a node can give when the pressure is low. |
| [`tankArea`](#tankarea) | Tells you the floor area of a round tank. |
| [`tankVolume`](#tankvolume) | Tells you how much water a round tank holds at a given level. |
| [`tankStep`](#tankstep) | Tells you the new water level of a tank after some time at a given inflow. |
| [`tankFillTime`](#tankfilltime) | Gives the time that a cylindrical tank needs to reach its limit at a constant inflow. |
| [`curveTankVolume`](#curvetankvolume) | Gives the water volume of a tank that has a volume curve, at a level. |
| [`curveTankLevel`](#curvetanklevel) | Gives the level of a tank that has a volume curve, for a volume. |
| [`curveTankFillTime`](#curvetankfilltime) | Gives the time that a tank with a volume curve needs to fill at a constant inflow. |
| [`curveTankStep`](#curvetankstep) | Gives the level of a tank with a volume curve after one time step. |
| [`patternFactor`](#patternfactor) | Tells you the demand multiplier for a time, from a pattern that repeats. |
| [`ggaSolve`](#ggasolve) | Finds the head at each junction and the flow in each pipe of a network, for one moment in time. |
| [`epsRun`](#epsrun) | Runs a network through time and gives the heads, flows and tank levels at each step. |
| [`epsRunCurveEuler`](#epsruncurveeuler) | Runs a network through time with tank volume curves, and moves the levels by the Euler step. |
| [`epsRunCurveTrap`](#epsruncurvetrap) | The same run with the trapezoidal level step. |
| [`inpCounts`](#inpcounts) | Counts the nodes and pipes in the text of a network file. |
| [`inpRead`](#inpread) | Reads a network from the text of a network file into your buffers. |
| `inpPatternRead` | Reads the multipliers of one pattern from the text of a network file. |
| `inpCurveRead` | Reads the points of one curve from the text of a network file. |
| `inpPumpRead` | Reads one pump of a network file: its curve and speed data. |
| `inpValveRead` | Reads one valve of a network file: its kind and setting. |
| `inpTimesRead` | Reads the duration, hydraulic step and pattern step of a network file. |
| `inpLengthFactor` | Gives the number that turns a length in a file unit system into metres. |
| `inpDiameterFactor` | Gives the number that turns a diameter in a file unit system into metres. |
| `inpConvertSi` | Reads a network file and converts its tables to SI units. |
| `inpWrite` | Writes the six core sections of a network as network file text. |
| `hazenWilliamsLossRhw` | Gives the head loss and its slope for the rounded Hazen-Williams law. |
| `darcyWeisbachLossCw` | Gives the head loss and its slope for Darcy-Weisbach with the Colebrook-White friction factor. |
| `sparsePcgSolve` | Solves a sparse SPD system in CSR form by Jacobi-preconditioned conjugate gradients; gives the iteration count, then the solution. |
| [`flowUnitFactor`](#flowunitfactor) | Gives the number that turns a flow in a file unit into m^3/s. |
| [`workLen`](#worklen) | Tells you how many values the work buffer of a network solve must hold. |
| [`checkSlices`](#checkslices) | Checks that your buffers have the right sizes for a network solve. |
| [`ldltSolve`](#ldltsolve) | Solves a set of linear equations with a symmetric matrix. |

### `hazenWilliamsResistance`

- **In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

- **Call:** `m.f64.hazenWilliamsResistance(length: Arg, diameter: Arg, c: Arg): number`. `m.f32.hazenWilliamsResistance` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `Arg` (a number) | m | pipe length in m. | Finite and more than 0. |
| `diameter` | `Arg` (a number) | m | inside diameter in m. | Finite and more than 0. |
| `c` | `Arg` (a number) | none | Hazen-Williams roughness number, no unit. | Finite and more than 0. |

- **Result:** The resistance `r`, so that the loss is `r` times the flow to a power. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: `length`, `diameter` or `c` is not finite or is not more than 0. It also fails when the result is too large for the number type (this can happen in `f32` for a very small pipe). Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.hazenWilliamsResistance(1000, 0.3, 130));
// Output: 457.3376783807699
```
- **Method:** One formula with the Hazen-Williams constant and the pipe size.

### `hazenWilliamsLoss`

- **In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

- **Call:** `m.f64.hazenWilliamsLoss(q: Arg, length: Arg, diameter: Arg, c: Arg): LossSlope`. `m.f32.hazenWilliamsLoss` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `Arg` (a number) | m^3/s | flow in m^3/s. | Finite. A negative value means the water flows the other way. |
| `length` | `Arg` (a number) | m | pipe length in m. | Finite and more than 0. |
| `diameter` | `Arg` (a number) | m | inside diameter in m. | Finite and more than 0. Do not give mm. |
| `c` | `Arg` (a number) | none | Hazen-Williams roughness number, no unit. | Finite and more than 0. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope (never below 0). The call returns `LossSlope`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: `q` is not finite. It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite in the number type. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
const { loss, slope } = m.f64.hazenWilliamsLoss(0.1, 1000, 0.3, 130);
console.log(loss, slope);
// Output: 6.4325790348371665 119.12183397846603
```
- **Method:** The Hazen-Williams power law of the flow, with its exact slope.

### `reynolds`

- **In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

- **Call:** `m.f64.reynolds(q: Arg, diameter: Arg, viscosity: Arg): number`. `m.f32.reynolds` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `Arg` (a number) | m^3/s | flow in m^3/s. | Finite. The sign is ignored. |
| `diameter` | `Arg` (a number) | m | inside diameter in m. | Finite and more than 0. |
| `viscosity` | `Arg` (a number) | m^2/s | kinematic viscosity of the water in m^2/s. | Finite and more than 0. Do not give dynamic viscosity. |

- **Result:** The Reynolds number, no unit. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: `q` is not finite. It also fails when `diameter` or `viscosity` is not finite or is not more than 0, or when the result is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.reynolds(0.1, 0.2, 1e-6));
// Output: 636619.7723675814
```
- **Method:** Flow speed times diameter, divided by the viscosity.

### `darcyFrictionFactor`

- **In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

- **Call:** `m.f64.darcyFrictionFactor(re: Arg, rel_roughness: Arg): number`. `m.f32.darcyFrictionFactor` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `Arg` (a number) | none | Reynolds number, no unit. | Finite and more than 0. |
| `rel_roughness` | `Arg` (a number) | m | wall roughness divided by diameter, no unit. | Finite and 0 or more. Do not give the roughness in m. |

- **Result:** The Darcy friction factor, no unit. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: `re` is not finite or is not more than 0. It also fails when `rel_roughness` is not finite or is below 0, or when the result is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.darcyFrictionFactor(1e5, 0.0005));
// Output: 0.020414920837419043
```
- **Method:** A straight formula for smooth flow, the Swamee-Jain formula for turbulent flow, and a smooth blend between them.

### `darcyWeisbachLoss`

- **In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

- **Call:** `m.f64.darcyWeisbachLoss(q: Arg, length: Arg, diameter: Arg, roughness: Arg, viscosity: Arg): LossSlope`. `m.f32.darcyWeisbachLoss` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `Arg` (a number) | m^3/s | flow in m^3/s. | Finite. |
| `length` | `Arg` (a number) | m | pipe length in m. | Finite and more than 0. |
| `diameter` | `Arg` (a number) | m | inside diameter in m. | Finite and more than 0. |
| `roughness` | `Arg` (a number) | m | wall roughness in m. | Finite and 0 or more. Do not give mm or a relative value. |
| `viscosity` | `Arg` (a number) | m^2/s | kinematic viscosity in m^2/s. | Finite and more than 0. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. The call returns `LossSlope`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: `q` is not finite. It also fails when `length`, `diameter` or `viscosity` is not finite or is not more than 0, when `roughness` is not finite or is below 0, or when a result is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
const { loss, slope } = m.f64.darcyWeisbachLoss(0.1, 1000, 0.3, 0.0003, 1e-6);
console.log(loss, slope);
// Output: 6.960519685443563 136.80386920155516
```
- **Method:** The Darcy-Weisbach formula with the friction factor of `darcy_friction_factor`.

### `colebrookFrictionFactor`

- **In plain words:** Gives the friction factor of a pipe and its slope, from the Colebrook equation. Use it when you want the factor and its slope together.

- **Call:** `m.f64.colebrookFrictionFactor(re: Arg, rel_roughness: Arg): FactorDerivative`. `m.f32.colebrookFrictionFactor` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |
| `rel_roughness` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |

- **Result:** The factor and its derivative. The call returns `FactorDerivative`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: Re or rel_roughness is not finite or not more than 0. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
const { factor, derivative } = m.f64.colebrookFrictionFactor(1e5, 0.0005);
console.log(factor, derivative);
// Output: 0.020327000158170384 -2.6617290843812084e-8
```
- **Method:** The Colebrook equation, solved by iteration.

### `churchillFrictionFactor`

- **In plain words:** Gives the friction factor of a pipe from the Churchill formula. It works for smooth, turbulent and in-between flow.

- **Call:** `m.f64.churchillFrictionFactor(re: Arg, rel_roughness: Arg): number`. `m.f32.churchillFrictionFactor` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |
| `rel_roughness` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |

- **Result:** The factor, no unit. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: Re or rel_roughness is not finite or not more than 0. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.churchillFrictionFactor(1e5, 0.0005));
// Output: 0.02041967419054865
```
- **Method:** The Churchill formula.

### `haalandFrictionFactor`

- **In plain words:** Gives the friction factor of a pipe from the Haaland formula. It is a quick estimate for turbulent flow.

- **Call:** `m.f64.haalandFrictionFactor(re: Arg, rel_roughness: Arg): number`. `m.f32.haalandFrictionFactor` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |
| `rel_roughness` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |

- **Result:** The factor, no unit. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: Re or rel_roughness is not finite or not more than 0. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.haalandFrictionFactor(1e5, 0.0005));
// Output: 0.02006662108299719
```
- **Method:** The Haaland formula.

### `manningLoss`

- **In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

- **Call:** `m.f64.manningLoss(q: Arg, length: Arg, diameter: Arg, n: Arg): LossSlope`. `m.f32.manningLoss` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `Arg` (a number) | m^3/s | flow in m^3/s. | Finite. |
| `length` | `Arg` (a number) | m | pipe length in m. | Finite and more than 0. |
| `diameter` | `Arg` (a number) | m | inside diameter in m. | Finite and more than 0. |
| `n` | `Arg` (a number) | s | Manning roughness in s/m^(1/3). | Finite and more than 0. Do not give a Hazen-Williams C. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. The call returns `LossSlope`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: `q` is not finite. It also fails when `length`, `diameter` or `n` is not finite or is not more than 0, or when a result is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
const { loss, slope } = m.f64.manningLoss(0.1, 1000, 0.3, 0.013);
console.log(loss, slope);
// Output: 10.694001445816049 213.880028916321
```
- **Method:** The Manning formula for a pipe that is full.

### `minorLoss`

- **In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

- **Call:** `m.f64.minorLoss(q: Arg, diameter: Arg, k: Arg): LossSlope`. `m.f32.minorLoss` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `Arg` (a number) | m^3/s | flow in m^3/s. | Finite. |
| `diameter` | `Arg` (a number) | m | inside diameter in m. | Finite and more than 0. |
| `k` | `Arg` (a number) | none | loss coefficient of the fitting, no unit. | Finite and 0 or more. It is not a length. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. The call returns `LossSlope`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: `q` is not finite. It also fails when `diameter` is not finite or is not more than 0, when `k` is not finite or is below 0, or when a result is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
const { loss, slope } = m.f64.minorLoss(0.1, 0.3, 2.5);
console.log(loss, slope);
// Output: 0.25510828068692815 5.1021656137385625
```
- **Method:** The loss is `k` times the velocity head of the flow.

### `pipeLoss`

- **In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

- **Call:** `m.f64.pipeLoss(law: Arg, pipe: Arg, q: Arg): LossSlope`. `m.f32.pipeLoss` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | `Arg` (a list of numbers) | m^2/s | the law to use: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s, more than 0) or Chezy-Manning. | - |
| `pipe` | `Arg` (a list of numbers) | m | the pipe data. | `length`, `diameter` and `roughness` are finite and more than 0. `minor_loss` is finite and 0 or more. The roughness is a C value, a wall roughness in m or a Manning n, as `law` says. |
| `q` | `Arg` (a number) | m^3/s | flow in m^3/s. | Finite. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. The call returns `LossSlope`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: The viscosity of the law is not finite or is not more than 0. It also fails when the pipe data are out of range, when `q` is not finite, or when a result is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
const { loss, slope } = m.f64.pipeLoss([0, 1e-6], [0, 1, 1000, 0.3, 130, 0, 1], 0.1);
console.log(loss, slope);
// Output: 6.4325790348371665 119.12183397846603
```
- **Method:** The chosen law gives the main loss. The loss of the fittings is added when `minor_loss` is more than 0.

### `pumpCurveOnePoint`

- **In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

- **Call:** `m.f64.pumpCurveOnePoint(flow: Arg, head: Arg): PumpCurve`. `m.f32.pumpCurveOnePoint` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flow` | `Arg` (a number) | m^3/s | design flow in m^3/s. | Finite and more than 0. |
| `head` | `Arg` (a number) | m | design head in m. | Finite and more than 0. |

- **Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2). The call returns `PumpCurve`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: `flow` or `head` is not finite or is not more than 0. It also fails when a result is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
const { h0, r, c } = m.f64.pumpCurveOnePoint(0.1, 50);
console.log(h0, r, c);
// Output: 66.66666666666667 1666.6666666666667 2
```
- **Method:** The head at no flow is 4/3 of the design head. The head falls to 0 at twice the design flow.

### `pumpCurveThreePoints`

- **In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

- **Call:** `m.f64.pumpCurveThreePoints(points: Arg): PumpCurve`. `m.f32.pumpCurveThreePoints` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | `Arg` (a list of numbers) | m^3/s | three pairs `[flow, head]`. | Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0). |

- **Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent. The call returns `PumpCurve`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: A value is not finite, the first flow is not 0, the flows do not rise, or the heads do not fall. It also fails when `r` or `c` is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
const { h0, r, c } = m.f64.pumpCurveThreePoints([0, 60, 0.1, 50, 0.2, 30]);
console.log(h0, r, c);
// Output: 60 384.5585757936908 1.584962500721156
```
- **Method:** It solves for the drop factor and the exponent so that the curve goes through the three points.

### `pumpGain`

- **In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

- **Call:** `m.f64.pumpGain(curve: Arg, speed: Arg, q: Arg): PumpGain`. `m.f32.pumpGain` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `Arg` (a list of numbers) | - | `[h0, r, c]` from a curve function. | All values are finite. `h0` is more than 0, `r` is 0 or more and `c` is more than 0. |
| `speed` | `Arg` (a number) | none | speed as a ratio of the full speed (1 is full speed), no unit. | Finite and more than 0. Do not give rpm. |
| `q` | `Arg` (a number) | m^3/s | flow in m^3/s. | Finite and 0 or more. |

- **Result:** A pair `[h, dh/dq]`: the head gain in m and its slope (never above 0). The call returns `PumpGain`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: `curve`, `speed` or `q` is out of range. It also fails when a result is not finite (the slope at no flow when `c` is below 1). Correct that input.
- **Example:** `m` comes from `await load()`.

```js
const c = m.f64.pumpCurveOnePoint(0.1, 50);
const curve = [c.h0, c.r, c.c];
const { gain, slope } = m.f64.pumpGain(curve, 1, 0.1);
console.log(gain, slope);
// Output: 50 -333.33333333333337
```
- **Method:** The curve at full speed, scaled with the pump affinity laws.

### `pumpFlowAtHead`

- **In plain words:** Gives the flow of a pump at a given head, and the slope.

- **Call:** `m.f64.pumpFlowAtHead(curve: Arg, speed: Arg, head: Arg): PumpFlow`. `m.f32.pumpFlowAtHead` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `Arg` (a list of numbers) | - | A value or record that the call needs. | The type is in the Call line. |
| `speed` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |
| `head` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |

- **Result:** The flow in m^3/s and the derivative. The call returns `PumpFlow`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: The curve, speed or head is not valid. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
const c = m.f64.pumpCurveOnePoint(0.1, 50);
const curve = [c.h0, c.r, c.c];
const { flow, derivative } = m.f64.pumpFlowAtHead(curve, 1, 40);
console.log(flow, derivative);
// Output: 0.1264911064067352 -0.0023717082451262844
```
- **Method:** The inverse of the pump curve.

### `emitterFlow`

- **In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

- **Call:** `m.f64.emitterFlow(coefficient: Arg, exponent: Arg, pressure: Arg): FlowSlope`. `m.f32.emitterFlow` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coefficient` | `Arg` (a number) | m^3/s | flow in m^3/s at 1 m of pressure head. | Finite and 0 or more. |
| `exponent` | `Arg` (a number) | none | power of the pressure, no unit. | Finite and more than 0. |
| `pressure` | `Arg` (a number) | m | pressure head in m. | Finite. Do not give Pa. |

- **Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0. The call returns `FlowSlope`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: `coefficient` is not finite or is below 0. It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
const { flow, slope } = m.f64.emitterFlow(0.5, 0.5, 20);
console.log(flow, slope);
// Output: 2.23606797749979 0.05590169943749474
```
- **Method:** A power law of the pressure head.

### `pressureDemand`

- **In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

- **Call:** `m.f64.pressureDemand(required: Arg, p_min: Arg, p_required: Arg, pressure: Arg, exponent: Arg): FlowSlope`. `m.f32.pressureDemand` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `required` | `Arg` (a number) | m^3/s | full demand in m^3/s. | Finite and 0 or more. |
| `p_min` | `Arg` (a number) | m | pressure head in m at or below which the flow is 0. | Finite. |
| `p_required` | `Arg` (a number) | m | pressure head in m at or above which the flow is the full demand. | Finite and more than `p_min`. |
| `pressure` | `Arg` (a number) | m | the pressure head in m. | Finite. It is the fourth argument. |
| `exponent` | `Arg` (a number) | none | power for the range between the two limits, no unit. | Finite and more than 0. |

- **Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. The call returns `FlowSlope`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: `required` is not finite or is below 0. It also fails when a pressure is not finite, when `p_required` is not more than `p_min`, when `exponent` is not finite or is not more than 0, or when a result is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
const { flow, slope } = m.f64.pressureDemand(0.01, 5, 25, 15, 0.5);
console.log(flow, slope);
// Output: 0.0070710678118654745 0.0003535533905932737
```
- **Method:** Between the two limits the flow is the full demand times a power of the share of the pressure range.

### `tankArea`

- **In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

- **Call:** `m.f64.tankArea(tank: Arg): number`. `m.f32.tankArea` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | `Arg` (a list of numbers) | m | the tank data. | Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0. |

- **Result:** The area in m^2. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: A field of the tank is out of range. It also fails when the area is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.tankArea([0, 2, 0, 5, 10]));
// Output: 78.53981633974483
```
- **Method:** Pi times the diameter squared, divided by 4.

### `tankVolume`

- **In plain words:** Tells you how much water a round tank holds at a given level.

- **Call:** `m.f64.tankVolume(tank: Arg, level: Arg): number`. `m.f32.tankVolume` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | `Arg` (a list of numbers) | - | the tank data, as for `tank_area`. | - |
| `level` | `Arg` (a number) | m | water depth above the tank bottom in m. | Finite and from `min_level` to `max_level`. |

- **Result:** The volume in m^3. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: A field of the tank is out of range. It also fails when `level` is not finite or is outside the limits, or when the volume is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.tankVolume([0, 2, 0, 5, 10], 2));
// Output: 157.07963267948966
```
- **Method:** The area times the level.

### `tankStep`

- **In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

- **Call:** `m.f64.tankStep(tank: Arg, level: Arg, inflow: Arg, dt: Arg): number`. `m.f32.tankStep` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | `Arg` (a list of numbers) | - | the tank data, as for `tank_area`. | - |
| `level` | `Arg` (a number) | m | the present depth in m. | Finite and from `min_level` to `max_level`. |
| `inflow` | `Arg` (a number) | m^3/s | net flow into the tank in m^3/s. | Finite. A negative value means the tank drains. |
| `dt` | `Arg` (a number) | s | time step in s. | Finite and more than 0. |

- **Result:** The new level in m. It stays between `min_level` and `max_level`. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: A field of the tank is out of range or `level` is out of range. It also fails when `inflow` is not finite, when `dt` is not finite or is not more than 0, or when the level is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.tankStep([0, 2, 0, 5, 10], 2, 0.05, 60));
// Output: 2.038197186342055
```
- **Method:** The level changes by the inflow times `dt`, divided by the area. Then the level is cut to the limits.

### `tankFillTime`

- **In plain words:** Gives the time that a cylindrical tank needs to reach its limit at a constant inflow.

- **Call:** `m.f64.tankFillTime(tank: Arg, level: Arg, inflow: Arg): number`. `m.f32.tankFillTime` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | `Arg` (a list of numbers) | - | A value or record that the call needs. | The type is in the Call line. |
| `level` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |
| `inflow` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |

- **Result:** The time in s. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: The tank, level or inflow is not valid. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.tankFillTime([0, 2, 0, 5, 10], 2, 0.05));
// Output: 4712.38898038469
```
- **Method:** Volume to fill, divided by the inflow.

### `curveTankVolume`

- **In plain words:** Gives the water volume of a tank that has a volume curve, at a level.

- **Call:** `m.f64.curveTankVolume(curve: Arg, level: Arg): number`. `m.f32.curveTankVolume` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `Arg` (a list of numbers) | - | A value or record that the call needs. | The type is in the Call line. |
| `level` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |

- **Result:** The volume in m^3. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: The curve is not valid or the level is outside it. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.curveTankVolume([3, [0, 0], [2, 100], [4, 250]], 3));
// Output: 175
```
- **Method:** Linear interpolation in the curve.

### `curveTankLevel`

- **In plain words:** Gives the level of a tank that has a volume curve, for a volume.

- **Call:** `m.f64.curveTankLevel(curve: Arg, volume: Arg): number`. `m.f32.curveTankLevel` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `Arg` (a list of numbers) | - | A value or record that the call needs. | The type is in the Call line. |
| `volume` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |

- **Result:** The level in m. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: The curve is not valid or the volume is outside it. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.curveTankLevel([3, [0, 0], [2, 100], [4, 250]], 100));
// Output: 2
```
- **Method:** Linear interpolation in the curve.

### `curveTankFillTime`

- **In plain words:** Gives the time that a tank with a volume curve needs to fill at a constant inflow.

- **Call:** `m.f64.curveTankFillTime(curve: Arg, level: Arg, inflow: Arg): number`. `m.f32.curveTankFillTime` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `Arg` (a list of numbers) | - | A value or record that the call needs. | The type is in the Call line. |
| `level` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |
| `inflow` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |

- **Result:** The time in s. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: The curve, level or inflow is not valid. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.curveTankFillTime([3, [0, 0], [2, 100], [4, 250]], 3, 0.5));
// Output: 150
```
- **Method:** Volume to fill, divided by the inflow.

### `curveTankStep`

- **In plain words:** Gives the level of a tank with a volume curve after one time step.

- **Call:** `m.f64.curveTankStep(curve: Arg, level: Arg, inflow: Arg, dt: Arg): number`. `m.f32.curveTankStep` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `Arg` (a list of numbers) | - | A value or record that the call needs. | The type is in the Call line. |
| `level` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |
| `inflow` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |
| `dt` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |

- **Result:** The new level in m. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: The curve, level, inflow or time step is not valid. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.curveTankStep([3, [0, 0], [2, 100], [4, 250]], 3, 0.5, 60));
// Output: 3.4000000000000004
```
- **Method:** Volume balance, then the curve gives the level.

### `patternFactor`

- **In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

- **Call:** `m.f64.patternFactor(factors: Arg, step: Arg, time: Arg): number`. `m.f32.patternFactor` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `factors` | `Arg` (a list of numbers) | none | the pattern, one or more values with no unit. | Each value is finite and 0 or more. |
| `step` | `Arg` (a number) | s | the time that one value lasts, in s. | Finite and more than 0. |
| `time` | `Arg` (a number) | s | the time in s. | Finite and 0 or more. |

- **Result:** The multiplier, no unit. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: `factors` is empty or holds a bad value. It also fails when `step` is not finite or is not more than 0, when `time` is not finite or is below 0, or when the result is not finite. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.patternFactor([3, 0.8, 1, 1.2], 3600, 5400));
// Output: 1
```
- **Method:** It counts how many steps have passed and takes that value of the list. The list starts again at its end.

### `ggaSolve`

- **In plain words:** Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known.

- **Call:** `m.f64.ggaSolve(net: Arg, slot: Arg, options: Arg, work: Arg, heads: Arg, flows: Arg): Values`. `m.f32.ggaSolve` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | `Arg` (a list of numbers) | m | the network: junctions (elevation in m, demand in m^3/s), fixed-head nodes (head in m) and pipes. | All values are finite and the pipe data are valid. |
| `slot` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |
| `options` | `Arg` (a list of numbers) | - | the stop rule. | `tolerance` is finite and more than 0. `max_iterations` is 1 or more. |
| `work` | `Arg` (a list of numbers) | - | A value or record that the call needs. | The type is in the Call line. |
| `heads` | `Arg` (a list of numbers) | - | A value or record that the call needs. | The type is in the Call line. |
| `flows` | `Arg` (a list of numbers) | - | A value or record that the call needs. | The type is in the Call line. |

- **Result:** The heads in m and the flows in m^3/s in your buffers, with the number of rounds and the last change. The call returns `Values`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: The network, the options or the buffer sizes are not valid. It also fails when a junction has no path of open pipes to a fixed-head node, when the solve does not settle within `max_iterations`, when a result is not finite, or when `loss` fails. Correct that input.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** The global gradient method: it guesses the flows and improves them in rounds until the change is small.

### `epsRun`

- **In plain words:** Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling.

- **Call:** `m.f64.epsRun(model: Arg, options: Arg, buffers: Arg, results: Arg): Values`. `m.f32.epsRun` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Arg` (a list of numbers) | s | the network, the tanks, the demand pattern and the steps. | Times in s, levels and heads in m, flows in m^3/s. |
| `options` | `Arg` (a list of numbers) | - | as for `gga_solve`. | - |
| `buffers` | `Arg` (a list of numbers) | - | A value or record that the call needs. | The type is in the Call line. |
| `results` | `Arg` (a list of numbers) | - | A value or record that the call needs. | The type is in the Call line. |

- **Result:** The heads, flows and tank levels for every step, in your arrays. The call returns `Values`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: A tank, the network, the pattern, a step, `steps`, the options or a buffer length is not valid. It also fails when the solve of a step fails, or when a time, demand, tank head or inflow is not finite. After an error the arrays hold partial values. Correct that input.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** For each step it sets the demands from the pattern, solves the network with `gga_solve`, and moves each tank with the rule of `tank_step`.

### `epsRunCurveEuler`

- **In plain words:** Runs a network through time when the tanks do not have a constant area. Each tank has a table of level and volume. It moves each tank level with the explicit Euler step.

- **Call:** `m.f64.epsRunCurveEuler(model: Arg, curves: Arg, options: Arg, buffers: Arg, results: Arg): Values`. `m.f32.epsRunCurveEuler` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Arg` (a list of numbers) | s | as for `epsRun`. | Times in s, levels and heads in m, flows in m^3/s. |
| `curves` | `Arg` (a list of numbers) | m, m^3 | The count of tanks, then the point count of each tank, then all pairs of level and volume. | One entry for each tank; 0 points means a cylinder tank; a curve has at least 2 points and covers the level limits. |
| `options` | `Arg` (a list of numbers) | - | as for `gga_solve`. | - |
| `buffers` | `Arg` (a list of numbers) | - | as for `epsRun`. | The work list needs the length of `epsRun`. |
| `results` | `Arg` (a list of numbers) | - | as for `epsRun`. | The type is in the Call line. |

- **Result:** The heads, flows and tank levels for every step, in your arrays. The call returns `Values`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` is `curves` when the curves are not valid. The other causes are those of `epsRun`.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** As `epsRun`, with the area of each tank taken from its volume curve.

### `epsRunCurveTrap`

- **In plain words:** Runs a network through time when the tanks do not have a constant area. Each tank has a table of level and volume. It moves each tank level with the trapezoidal step: it solves twice in each step.

- **Call:** `m.f64.epsRunCurveTrap(model: Arg, curves: Arg, options: Arg, buffers: Arg, results: Arg): Values`. `m.f32.epsRunCurveTrap` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Arg` (a list of numbers) | s | as for `epsRun`. | Times in s, levels and heads in m, flows in m^3/s. |
| `curves` | `Arg` (a list of numbers) | m, m^3 | The count of tanks, then the point count of each tank, then all pairs of level and volume. | One entry for each tank; 0 points means a cylinder tank; a curve has at least 2 points and covers the level limits. |
| `options` | `Arg` (a list of numbers) | - | as for `gga_solve`. | - |
| `buffers` | `Arg` (a list of numbers) | - | as for `epsRun`. | The work list needs `work_len(nj, np) + nj + np` values. |
| `results` | `Arg` (a list of numbers) | - | as for `epsRun`. | The type is in the Call line. |

- **Result:** The heads, flows and tank levels for every step, in your arrays. The call returns `Values`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` is `curves` when the curves are not valid. The other causes are those of `epsRun`.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** As `epsRun`, with the area of each tank taken from its volume curve.

### `inpCounts`

- **In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

- **Call:** `m.f64.inpCounts(text: Arg): InpCounts`. `m.f32.inpCounts` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `Arg` (a list of numbers) | - | the file content as UTF-8 text. | It is not a path. |

- **Result:** The number of junctions, reservoirs, tanks and pipes. The call returns `InpCounts`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: A section header is bad, or a data line comes before any section. It does not check the numbers. Correct that input.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** It scans the lines of the core sections and counts the data lines.

### `inpRead`

- **In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

- **Call:** `m.f64.inpRead(text: Arg, nj: Arg, nr: Arg, nt: Arg, np: Arg): Values`. `m.f32.inpRead` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `Arg` (a list of numbers) | - | the file content as UTF-8 text. | - |
| `nj` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |
| `nr` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |
| `nt` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |
| `np` | `Arg` (a number) | - | A value or record that the call needs. | The type is in the Call line. |

- **Result:** The ids, junctions, reservoirs, tanks and pipes in your buffers, with the flow unit and the loss formula of the file. The numbers are not converted. The default flow unit is gallons per minute. The call returns `Values`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: A buffer has the wrong length, or the file has a format error. After an error the buffers can hold partial values. Correct that input.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** It reads the lines of each section in turn and fills the buffers.

### `flowUnitFactor`

- **In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

- **Call:** `m.f64.flowUnitFactor(units: Arg): number`. `m.f32.flowUnitFactor` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `units` | `Arg` (a number) | - | the flow unit that `inp_read` returned (for example gallons per minute or litres per second). | - |

- **Result:** The factor. Multiply a file flow by it to get m^3/s. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: It never fails. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.flowUnitFactor(1));
// Output: 0.0000630901964
```
- **Method:** A fixed table of exact unit definitions.

### `workLen`

- **In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

- **Call:** `m.f64.workLen(junctions: Arg, pipes: Arg): number`. `m.f32.workLen` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `junctions` | `Arg` (a number) | - | the number of junctions. | A count, 0 or more. |
| `pipes` | `Arg` (a number) | - | the number of pipes. | A count, 0 or more. Keep both counts small enough that the result fits in the integer type. |

- **Result:** The length of the work buffer, as a count of values. The call returns `number`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: It never fails. It does not check the counts. Correct that input.
- **Example:** `m` comes from `await load()`.

```js
console.log(m.f64.workLen(3, 4));
// Output: 20
```
- **Method:** The number of junctions squared, plus the number of junctions, plus two times the number of pipes.

### `checkSlices`

- **In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

- **Call:** `m.f64.checkSlices(net: Arg, work: Arg, heads: Arg, flows: Arg): Values`. `m.f32.checkSlices` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | `Arg` (a list of numbers) | - | the network. | Only the counts of junctions and pipes are used. |
| `work` | `Arg` (a list of numbers) | - | the work buffer. | It holds at least `work_len` values. A longer buffer is fine. |
| `heads` | `Arg` (a list of numbers) | - | one value for each junction. | Fixed-head nodes are not counted. |
| `flows` | `Arg` (a list of numbers) | - | one value for each pipe. | Closed pipes are counted. |

- **Result:** Nothing, when all sizes are right. The call returns `Values`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: `work` is shorter than `work_len`, `heads` does not have one value for each junction, or `flows` does not have one value for each pipe. It checks them in this order. Correct that input.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** It compares the lengths of the buffers with the counts of the network.

### `ldltSolve`

- **In plain words:** Solves a set of linear equations with a symmetric matrix. The answer replaces the right-hand side.

- **Call:** `m.f64.ldltSolve(a: Arg, b: Arg): Values`. `m.f32.ldltSolve` takes the same arguments. It rounds the inputs to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Arg` (a list of numbers) | - | A value or record that the call needs. | The type is in the Call line. |
| `b` | `Arg` (a list of numbers) | - | A value or record that the call needs. | The type is in the Call line. |

- **Result:** The solution, written over `b`. The call returns `Values`.
- **Errors:** the call throws `FluidNetworkError`. Its `code` is `invalid_input` for a bad input, and `input` names it. Cause: The matrix is not positive definite or a length is wrong. Correct that input.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** The LDL^T factorisation.

## Measured inputs

A plain call and a call with measured inputs sit side by side below. Both give the same `value`, bit for bit.
Plain calls do not change: a plain number gives a plain result, with the same errors and the same type.

```js
import { load } from '@ricemath/fluid-network';

const m = await load();

// Plain call: a number.
console.log(m.f64.reynolds(0.1, 0.2, 1e-6));
// Output: 636619.7723675814

// Measured call: { value, stdDev } in the unit of the value. A plain number is an exact input.
const r = m.f64.reynolds({ value: 0.1, stdDev: 0.002 }, { value: 0.2, stdDev: 0.001 }, 1e-6);
console.log(r.value, r.stdDev, r.gradient);
// Output: 636619.7723675814 13124.252824141047 [ 6366197.7236758135, -3183098.8618379068, -636619772367.5814 ]
```

- The inputs are independent. `stdDev` is the square root of the sum of the squared, gradient-weighted deviations.
- Give the arguments in the same order as the plain call. Mix plain numbers and `{ value, stdDev }` as you need.
- A function with one result returns `{ value, stdDev, gradient, warnings, unavailable }`.
  A function with several results returns one `{ value, stdDev, gradient }` for each name (for example `flow` and `slope`),
  and `warnings` and `unavailable` for the call. `gradient` lists the partial derivatives in input order.
- `warnings` has `near_limit: <input>` when two standard deviations leave the range of an input or reach a corner.
  The same text goes to `console.warn`.
- A result that has no correct deviation is `null`, and `unavailable` gives the reason. If no result remains, the call throws.
- An invalid `stdDev` (negative, infinite or NaN) throws `FluidNetworkError` with `input` equal to `std_dev`.
- An uncertain object of another library is refused, because its correlations would be lost. Pass `{ value, stdDev }`.

Inputs that depend on each other need the correlation `r[i][j]`. Use the gradient `g` and the deviations `u`:
the variance is the sum over `i` and `j` of `g[i] * g[j] * u[i] * u[j] * r[i][j]`.

```js
const g = r.gradient;
const u = [0.002, 0.001, 0];
const rho = [[1, 0.5, 0], [0.5, 1, 0], [0, 0, 1]];
let variance = 0;
g.forEach((gi, i) => g.forEach((gj, j) => { variance += gi * gj * u[i] * u[j] * rho[i][j]; }));
console.log(Math.sqrt(variance));
// Output: 11476.826161227638
```

The guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md) has a worked example, warnings, unavailable outputs and linked inputs.

## Errors

A failed call throws `FluidNetworkError`. It extends `Error` and has these members:

- `status`: the number that the module returns.
- `code`: the name of the status, for example `invalid_input`.
- `input`: the name of the input at fault.
- `reason`: the cause in words.

The low byte of `status` is the error kind. Compare `status & 0xff` with `STATUS`.
For a malformed call, `status` is `STATUS.BAD_CALL`.

| `STATUS` name | Value |
|---|---:|
| `OK` | 0 |
| `INVALID_INPUT` | 1 |
| `SINGULAR` | 2 |
| `NO_CONVERGENCE` | 3 |
| `NO_VALUE` | 4 |
| `PARSE` | 5 |
| `NULL_POINTER` | 6 |
| `PANIC` | 7 |
| `UNKNOWN_ERROR` | 8 |
| `BAD_CALL` | 100 |

A panic in the module is different. It throws `WebAssembly.RuntimeError`.

## Number types

- Units are SI: lengths, heads and levels in m, flows in m^3/s, time in s.
- Pressure arguments are pressure heads in m, not pressures in Pa.
- `inpRead` keeps the values and units of the input file.
- `f64` calculates in double precision.
- `f32` rounds the floating inputs to f32. It widens the f32 results to JavaScript numbers.
- Integer, enum, boolean and UTF-8 byte inputs stay exact.
- Counts and indices are nonnegative integers of 16777216 or less.
- One call takes 16777216 argument values or less.
- The tests of the repository compare every result bit of the module with the native Rust build.
- This comparison does not prove accuracy for real networks. Check the model and the results before use.
- The package does not assess if a network is adequate.

Use one module instance for each thread. Calls are synchronous.
A callback must not call the same instance again. Load a second instance for that.

<!-- number-forms:begin -->
Suffix forms omitted from this package:

- `reynolds` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `darcy_friction_factor` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `darcy_weisbach_loss` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `colebrook_friction_factor` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `churchill_friction_factor` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `haaland_friction_factor` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `emitter_flow` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `pressure_demand` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `eps_run` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `eps_run_curve_euler` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `eps_run_curve_trap` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `gga_solve` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `hazen_williams_resistance` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `hazen_williams_loss` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `inp_read` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `flow_unit_factor` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `inp_pattern_read` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `inp_curve_read` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `inp_pump_read` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `inp_valve_read` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `inp_times_read` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `inp_length_factor` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `inp_diameter_factor` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `inp_convert_si` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `inp_write` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `pipe_loss` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `hazen_williams_loss_rhw` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `darcy_weisbach_loss_cw` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `ldlt_solve` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `manning_loss` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `minor_loss` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `check_slices` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `pump_curve_one_point` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `pump_curve_three_points` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `pump_gain` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `pump_flow_at_head` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `bulk_decay` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `wall_rate_first_order` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `node_mix` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `pipe_step_outlet_lag` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `pipe_travel_time` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `tank_cmix_step` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `tank_fifo_outflow` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `tank_lifo_outflow` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `sparse_pcg_solve` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `tank_area` (f32): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `tank_volume` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `tank_step` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `pattern_factor` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `curve_tank_volume` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `curve_tank_level` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `tank_fill_time` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `curve_tank_fill_time` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `curve_tank_step` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `tank_event_time_lin` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `curve_tank_event_time_lin` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
- `event_step` (f32, ratio): the slot binding carries a list, record, array, text or enum; it has no typed real-input layout.
<!-- number-forms:end -->

## Accuracy

- The tests compare every result bit of the module with the native Rust build of the same formulas. No result differs.
- This comparison shows that the module and the native build agree. It does not prove accuracy for real networks. Check the model and the results before use.

The batch functions are in the Rust library only.
Not in this language: batch_kernel, force_scalar_kernel, reynolds_batch, minor_loss_batch

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-10):** first release of the npm package `@ricemath/fluid-network`. It wraps a WebAssembly module and has TypeScript types. Use Node 22 or later.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-network/issues).

## Technical notes

The argument layout of each function is in the [module table](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/wasm.md#module-abi). The package passes a build check of the `.wasm` file, a bit comparison with the native build and a type check of `fluid-network.d.ts`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
