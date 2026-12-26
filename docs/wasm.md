# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: Module ABI and 34 core calls | done |
| 2: JavaScript wrapper | done |
| 3: Types and fixture replay in the gate | done |
| 4: Wrapper guide and example | done |

## Install from npm

Install the package:

```sh
npm install @ricemath/fluid-network
```

Use Node 22 or later. The package is an ES module only.
The [npm page](https://www.npmjs.com/package/@ricemath/fluid-network) shows how to use the package.

## Build

Use this section to build the module from source.
The owner installs the target once with `rustup target add wasm32-unknown-unknown`.
From the repository root, build the module:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-fluid-network-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_fluid_network_wasm.wasm`.

## Use from Node

Use Node 22 and the local ES module `wasm/js/fluid-network.js`. `load` takes module
bytes, not a path: read the file with `readFile` from `node:fs/promises`, then await
`load(bytes)`. Call the returned `f64` or `f32` members; the wrapper section below
lists argument and result shapes and shows error handling.

Run the complete example from the repository root:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_fluid_network_wasm.wasm
```

## Rules

- Use one module instance per thread. Calls are synchronous; callbacks must not
  reenter the active instance. For a callback that calls this module, load a
  separate instance.
- The import list contains only
  `env.rm_fluidnetwork_host_call(slot: u32, x: f64) -> f64`. The wrapper supplies
  it through `load(bytes, { hostCall })`; without a callback it returns NaN.
- The `f32` API rounds floating inputs to f32 and widens its f32 results to
  JavaScript numbers. Integer, enum, boolean and UTF-8 byte slots remain exact.
- Counts and indices are nonnegative integers at most 16777216. The argument
  list has a limit of 16777216 values; invalid calls report `bad_call` (100).
- A panic traps as a `WebAssembly.RuntimeError`. Ordinary failed calls throw
  `FluidNetworkError` with `status`, `code`, `input` and `reason`.
- The package is public and has no dependencies.

## Module ABI

Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-fluid-network-wasm`. The only import is `env.rm_fluidnetwork_host_call(slot: u32, x: f64) -> f64`. The module also exports its linear `memory`; linked C library exports are available as well.

Call `rm_fluidnetwork_wasm_args(count: u32) -> u32`, write `count` f64 slots at the returned byte address, then call `rm_fluidnetwork_wasm_call(function: u32) -> i32` or `rm_fluidnetwork_wasm_call_f32(function: u32) -> i32`. The f32 form rounds each floating argument through the core `Float` trait, then widens results to f64. Integers, enum codes, booleans and UTF-8 bytes remain exact. Counts and indices are nonnegative integers up to 16777216. Lists larger than 16777216 slots, unknown functions, invalid encodings and wrong argument counts return 100 (`bad_call`). Status 0 means success; other statuses and detail fields use the C library codes in [c-api.md](c-api.md). Results are empty after failure. A successful call clears the detail record.

`rm_fluidnetwork_wasm_result_ptr() -> u32` and `rm_fluidnetwork_wasm_result_len() -> u32` describe f64 results. `rm_fluidnetwork_wasm_error_ptr() -> u32` addresses the C detail: code i32, set u32, expected/found/index u64, expected_value/found_value f64, field[32] and reason[128] null-terminated UTF-8 bytes (offsets 0, 4, 8, 16, 24, 32, 40, 48, 80; 208 bytes). Wide integer values use `f64::from_bits` slots rather than numeric rounding; a JavaScript wrapper must expose these as BigInt. `rm_fluidnetwork_wasm_function_count() -> u32` returns 34; `rm_fluidnetwork_wasm_function_name(function: u32) -> u32` returns a static C string address, or 0 for an unknown number. `rm_fluidnetwork_wasm_status_name(status: i32) -> u32` and `rm_fluidnetwork_wasm_version() -> u32` return static C strings. All addresses are byte offsets in wasm32 memory. Storage is thread-local. Argument/result addresses last until the next allocation or call; recreate memory views after memory growth. Callbacks are synchronous and must not reenter these exports. For pipe k, GGA calls `slot + 2*k` for loss and `slot + 2*k + 1` for slope.

`list(x)` starts with an element count; `records(x)` starts with a record count. `rest(x)` consumes remaining slots. Fixed records flatten in declaration order: junction=(elevation,demand), fixed=(head), tank=(elevation,init_level,min_level,max_level,diameter), pipe=(start,end,length,diameter,roughness,minor_loss,open), options=(tolerance,max_iterations), law=(kind,viscosity). Law kinds are 0 Hazen-Williams, 1 Darcy-Weisbach, 2 Chezy-Manning. Open is 0 or 1. Unit codes 0..9 follow the C API. Network `net` is records(junctions), records(fixed), records(pipes). EPS model is records(junctions), records(reservoirs), records(tanks), records(pipes), law, list(pattern), pattern_step, hydraulic_step, steps. EPS buffers are list(work), records(junctions), records(fixed); results are list(heads), list(flows), rest(levels). INP table capacities nj,nr,nt,np size both IDs and values. Outputs follow table field order: junction IDs, junctions, reservoir IDs, reservoirs, tank IDs, tanks, pipe IDs, pipes; each ID is (UTF-8 byte offset in input text, byte length). Numeric records use layouts above. INP options end with units then headloss (0 H-W, 1 D-W, 2 C-M). No result slice has a length prefix; input counts determine boundaries.

| Number | Function | Argument slots | Result slots |
|---|---|---|---|
| 0 | `emitter_flow` | coefficient, exponent, pressure | flow, slope |
| 1 | `pressure_demand` | required, p_min, p_required, pressure, exponent | flow, slope |
| 2 | `reynolds` | q, diameter, viscosity | value |
| 3 | `darcy_friction_factor` | re, rel_roughness | value |
| 4 | `darcy_weisbach_loss` | q, length, diameter, roughness, viscosity | loss, slope |
| 5 | `colebrook_friction_factor` | re, rel_roughness | factor, derivative |
| 6 | `churchill_friction_factor` | re, rel_roughness | factor |
| 7 | `haaland_friction_factor` | re, rel_roughness | factor |
| 8 | `hazen_williams_resistance` | length, diameter, c | resistance |
| 9 | `hazen_williams_loss` | q, length, diameter, c | loss, slope |
| 10 | `work_len` | junctions, pipes | length |
| 11 | `check_slices` | net, list(work), list(heads), rest(flows) | empty |
| 12 | `ldlt_solve` | list(a), rest(b) | a then b, overwritten |
| 13 | `gga_solve` | net, slot, options, list(work), list(heads), rest(flows) | heads, flows, iterations, change |
| 14 | `inp_counts` | rest(UTF-8 bytes) | junctions, reservoirs, tanks, pipes |
| 15 | `inp_read` | list(UTF-8 bytes), nj, nr, nt, np | tables, units, headloss |
| 16 | `flow_unit_factor` | units | factor |
| 17 | `manning_loss` | q, length, diameter, n | loss, slope |
| 18 | `minor_loss` | q, diameter, k | loss, slope |
| 19 | `pipe_loss` | law, pipe, q | loss, slope |
| 20 | `pump_curve_one_point` | flow, head | h0, r, c |
| 21 | `pump_curve_three_points` | q0, h0, q1, h1, q2, h2 | h0, r, c |
| 22 | `pump_gain` | curve[3], speed, q | gain, slope |
| 23 | `pump_flow_at_head` | curve[3], speed, head | flow, derivative |
| 24 | `tank_area` | tank | area |
| 25 | `tank_volume` | tank, level | volume |
| 26 | `tank_step` | tank, level, inflow, dt | level |
| 27 | `pattern_factor` | list(factors), step, time | factor |
| 28 | `curve_tank_volume` | records(curve[2]), level | volume |
| 29 | `curve_tank_level` | records(curve[2]), volume | level |
| 30 | `tank_fill_time` | tank, level, inflow | time |
| 31 | `curve_tank_fill_time` | records(curve[2]), level, inflow | time |
| 32 | `curve_tank_step` | records(curve[2]), level, inflow, dt | level |
| 33 | `eps_run` | eps_model, options, buffers, results | heads, flows, levels |

The two tank curve runs come after the numbers of the C list, at numbers 60 and 61. Slots: eps_model, curves (count of tanks, point count of each tank, then the level and volume pairs), options, buffers, results.

| Number | Function | Result |
|---|---|---|
| 60 | `eps_run_curve_euler` | heads, flows, levels |
| 61 | `eps_run_curve_trap` | heads, flows, levels |

## JavaScript wrapper

`wasm/js/fluid-network.js` is an ES module for Node 22 and browsers with JSDoc types and hand-written declarations in `wasm/js/fluid-network.d.ts`. It has no static import and no `require`, and it computes nothing: every number comes from the module. `load()` with no argument reads the module packaged next to the JavaScript file (`ricemath_fluid_network_wasm.wasm`): in Node with `node:fs/promises` (dynamic import), in a browser with `fetch`. `load(bytes)` and `load(module)` read nothing. `wasm/build-npm.sh` makes the npm package `@ricemath/fluid-network`; `.github/workflows/npm.yml` publishes it.

Exports:

- `STATUS`: frozen object with the C kinds (`OK` 0 to `UNKNOWN_ERROR` 8) and `BAD_CALL: 100`.
- `FluidNetworkError`: extends `Error`; members `status`, `code` (the status name), `input` (the detail field) and `reason`.
- `load(source, options?)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. It resolves to exactly `version`, `exports`, `functionNames`, `f64` and `f32`. `options.hostCall(slot, x)` serves the callbacks of `gga_solve`; it defaults to NaN. The function numbers are found by name in `functionNames`; the wrapper keeps no table of numbers.

Each precision object (`f64`, `f32`) has `call(name, args)` and one camelCase member per function, made from one table. Arguments are slots as in the table above: numbers, `BigInt` for wide integers, or nested lists of them. The views of the memory are made after each export call. An unknown name throws status 100 and makes no call. A failed call throws `FluidNetworkError` with the C status and the detail. A result with one number returns the number; a result with named fields returns a frozen object with those names; the other results return a frozen object `{ values }`.

| Member | Function | Result |
|---|---|---|
| `emitterFlow`, `pressureDemand` | `emitter_flow`, `pressure_demand` | `{ flow, slope }` |
| `darcyWeisbachLoss`, `hazenWilliamsLoss`, `manningLoss`, `minorLoss`, `pipeLoss` | same names in snake case | `{ loss, slope }` |
| `colebrookFrictionFactor` | `colebrook_friction_factor` | `{ factor, derivative }` |
| `pumpCurveOnePoint`, `pumpCurveThreePoints` | `pump_curve_one_point`, `pump_curve_three_points` | `{ h0, r, c }` |
| `pumpGain`, `pumpFlowAtHead` | `pump_gain`, `pump_flow_at_head` | `{ gain, slope }`, `{ flow, derivative }` |
| `inpCounts` | `inp_counts` | `{ junctions, reservoirs, tanks, pipes }` |
| `checkSlices`, `ldltSolve`, `ggaSolve`, `inpRead`, `epsRun`, `epsRunCurveEuler`, `epsRunCurveTrap` | same names in snake case | `{ values }` |
| every other member | same name in snake case | one number |

```js
import { readFile } from 'node:fs/promises';
import { load, FluidNetworkError } from './wasm/js/fluid-network.js';

const m = await load(await readFile('ricemath_fluid_network_wasm.wasm'));
console.log(m.f64.reynolds(0.1, 0.2, 0.000001));
try {
  m.f64.reynolds(0.1, 0, 0.000001);
} catch (e) {
  if (e instanceof FluidNetworkError) console.log(e.status, e.code, e.input);
}
```

## Measured inputs

The module has two more calls: `rm_fluidnetwork_wasm_propagate` and `rm_fluidnetwork_wasm_propagate_f32`. They take the
number of a function of the table above, call the uncertainty calculation of the core and leave the plain calls as they are.
The input slots are the `N` values, then the `N` standard deviations, in plain order. For each result the output slots are:
value, standard deviation, note (0 none, 1 near limit, 2 unavailable), the one-based number of the input in the note, the byte
count of the reason, the reason bytes, then `N` gradient entries. The calls work for the 20 functions with a core uncertainty
form: `emitter_flow`, `pressure_demand`, `reynolds`, the friction factors, the loss functions, the Hazen-Williams
resistance, `pump_curve_one_point` and the quality functions. Other numbers give status 100.

The wrapper uses them when an argument of such a member is not a number. The numeric path runs first and has no extra cost.

```js
import { readFile } from 'node:fs/promises';
import { load } from './wasm/js/fluid-network.js';

const m = await load(await readFile('ricemath_fluid_network_wasm.wasm'));
// Plain call, then the same call with measured inputs. Plain calls do not change. The inputs are independent.
console.log(m.f64.reynolds(0.1, 0.2, 0.000001));
console.log(m.f64.reynolds({ value: 0.1, stdDev: 0.002 }, 0.2, 0.000001).gradient);
```

For dependent inputs, use the gradient `g` and the deviations `u`: the variance is the sum over `i` and `j` of
`g[i] g[j] u[i] u[j] r[i][j]`. `wasm/tests/uncertain.mjs` checks the calls against `tests/data/uncertain_reference.tsv`.

## Tests and proof of equal bits

Given Node and the wasm32-unknown-unknown target, `tools/gate.sh` builds the release
module, runs `wasm/tests/check-types.mjs`, and runs `wasm/tests/replay.mjs` against
`wasm/examples/fixture_results.rs`. Without either prerequisite the step prints
`SKIPPED:`. The scripts use only the Node standard library.

The native example embeds all twelve generated fixture tables and the eight input
files, checks each expected error, and emits tab-separated `R` records: precision,
function number, case number, argument bits, result bits, status, and detail field.
Each slot uses sixteen hexadecimal digits of its f64 representation (including
widened f32 results); an empty list or field is `-`. The final `END <count>` checks
completeness. Six additional records exercise the three protocol helpers in both
precisions. No generated fixture is changed.

GGA loss callbacks call `pipe_loss` through a separate module instance, avoiding
reentrant access to the active call state. The native `call_with_host` entry point
supplies the same callback. Replay compares every result bit, including NaN bits,
status and detail field, requires every function in both precisions, and compares
three named wrapper members with `call`. It reports at most twenty differences.
The type check compares runtime exports with source declarations in both
directions, checks both precision objects against `Functions`, and requires a
package that is not private and has no dependencies.

## Example

The inputs are synthetic test numbers. Every printed number comes from the module.
The gate runs `wasm/js/example.mjs` and compares its output with this block.

<!-- expected output of wasm/js/example.mjs -->
```text
hazenWilliamsLoss: {"loss":6.4325790348371665,"slope":119.12183397846603}
reynolds: 636619.7723675814
emitterFlow: {"flow":2.23606797749979,"slope":0.05590169943749474}
pumpCurveOnePoint: {"h0":66.66666666666667,"r":1666.6666666666667,"c":2}
reynolds f32: 636619.75
error: status 513 code invalid_input input diameter reason must be finite and greater than 0
```
