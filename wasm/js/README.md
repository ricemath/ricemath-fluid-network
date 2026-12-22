# @ricemath/fluid-network, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/bl <<cut 1539 chars by kit>>

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. It <<cut 102 chars by kit>>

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
| [`ggaSolve`](#ggasolve) 
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 51915 bytes)
