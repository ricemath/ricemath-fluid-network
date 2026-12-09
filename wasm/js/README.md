# @ricemath/fluid-network

This package calculates the hydraulics of water pipe networks: heads, flows, losses and levels of a
hydraulic network model. It is a JavaScript wrapper of a WebAssembly module. Every number comes from
the packaged `.wasm` file. The wrapper computes nothing.

## Install

```sh
npm install @ricemath/fluid-network
```

- Use Node 22 or later.
- The package is an ES module only. Use `import`.
- The package has no dependencies.

## Example (Node)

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

## Example (browser)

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
[module table](https://github.com/ricemath/ricemath-fluid-network/blob/HEAD/docs/wasm.md#module-abi).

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

## Numbers and accuracy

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

## Documentation

[WebAssembly module and JavaScript wrapper](https://github.com/ricemath/ricemath-fluid-network/blob/HEAD/docs/wasm.md)

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
