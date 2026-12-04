# Excel add-in

## Status

The Office.js custom functions, metadata, shared runtime, build, and checked example
are implemented. Nothing is published to AppSource or npm. The XLL chain follows;
this add-in uses Office.js and WebAssembly.

## Functions

Use namespace `FLUIDNETWORK`, for example `=FLUIDNETWORK.REYNOLDS(0.1,0.2,0.000001)`.
All calculations use double precision (`f64`); there is no Excel single-precision form.
Inputs are caller data in SI units unless a function explicitly retains input-file units.
The functions calculate hydraulic quantities; they do not assess network adequacy.
Every scalar floating input must be finite. Counts and indices are dimensionless
integers in 0..16777216 unless a narrower range is stated.

Arguments below appear in formula order. A range is read row by row. A result row
spills into adjacent columns; a result column spills down. Leave those cells empty.
`CHECK_SLICES` returns TRUE; `LDLT_SOLVE`, `INP_READ`, and `EPS_RUN` return columns.
The other multi-value results are rows with the order given in the result table below.
Excel installations with different formula separators may need semicolons in place of commas.

| Excel name | Arguments, units and ranges | Rust function |
|---|---|---|
| `FLUIDNETWORK.EMITTER_FLOW` | `coefficient`: Finite coefficient >= 0, m^3/s at 1 m of head.; `exponent`: Finite dimensionless exponent > 0.; `pressure`: Finite pressure head, m; <= 0 gives zero flow and slope. | `demand::emitter_flow` |
| `FLUIDNETWORK.PRESSURE_DEMAND` | `required`: Finite required flow >= 0, m^3/s.; `p_min`: Finite minimum pressure head, m.; `p_required`: Finite required pressure head > p_min, m.; `pressure`: Finite pressure head, m.; `exponent`: Finite dimensionless exponent > 0. | `demand::pressure_demand` |
| `FLUIDNETWORK.LDLT_SOLVE` | `a`: Dimensionless matrix range, row-major; at least n*n values, lower triangle read.; `b`: Dimensionless right-hand-side range, n values, read row by row. | `linalg::ldlt_solve` |
| `FLUIDNETWORK.WORK_LEN` | `junctions`: Dimensionless integer count >= 0, <= 16777216; result must fit wasm usize.; `pipes`: Dimensionless integer count >= 0, <= 16777216; result must fit wasm usize. | `model::work_len` |
| `FLUIDNETWORK.CHECK_SLICES` | `net`: Network slots: counted junction (m,m^3/s), fixed (m), pipe (indices,m,m,roughness,K,0/1) records.; `work`: Scratch range, dimensionless; at least work_len values.; `heads`: Head range, m; one per junction.; `flows`: Flow range, m^3/s; one per pipe. | `model::check_slices` |
| `FLUIDNETWORK.REYNOLDS` | `q`: Finite flow, m^3/s, either sign.; `diameter`: Finite diameter > 0, m.; `viscosity`: Finite kinematic viscosity > 0, m^2/s. | `darcy::reynolds` |
| `FLUIDNETWORK.DARCY_FRICTION_FACTOR` | `re`: Finite Reynolds number > 0, dimensionless.; `rel_roughness`: Finite roughness/diameter >= 0, dimensionless. | `darcy::darcy_friction_factor` |
| `FLUIDNETWORK.DARCY_WEISBACH_LOSS` | `q`: Finite flow, m^3/s, either sign.; `length`: Finite length > 0, m.; `diameter`: Finite diameter > 0, m.; `roughness`: Finite absolute roughness >= 0, m.; `viscosity`: Finite kinematic viscosity > 0, m^2/s. | `darcy::darcy_weisbach_loss` |
| `FLUIDNETWORK.COLEBROOK_FRICTION_FACTOR` | `re`: Finite Reynolds number >= 4000, dimensionless.; `rel_roughness`: Finite roughness/diameter in [0,1], dimensionless. | `darcy::colebrook_friction_factor` |
| `FLUIDNETWORK.CHURCHILL_FRICTION_FACTOR` | `re`: Finite Reynolds number > 0, dimensionless.; `rel_roughness`: Finite roughness/diameter in [0,1], dimensionless. | `darcy::churchill_friction_factor` |
| `FLUIDNETWORK.HAALAND_FRICTION_FACTOR` | `re`: Finite Reynolds number > 0, dimensionless.; `rel_roughness`: Finite roughness/diameter in [0,1], dimensionless. | `darcy::haaland_friction_factor` |
| `FLUIDNETWORK.HAZEN_WILLIAMS_RESISTANCE` | `length`: Finite length > 0, m.; `diameter`: Finite diameter > 0, m.; `c`: Finite coefficient > 0, dimensionless. | `headloss::hazen_williams_resistance` |
| `FLUIDNETWORK.HAZEN_WILLIAMS_LOSS` | `q`: Finite flow, m^3/s, either sign.; `length`: Finite length > 0, m.; `diameter`: Finite diameter > 0, m.; `c`: Finite coefficient > 0, dimensionless. | `headloss::hazen_williams_loss` |
| `FLUIDNETWORK.INP_COUNTS` | `text`: Input text in file units; supported junction, reservoir, tank, pipe and options sections. | `inp::inp_counts` |
| `FLUIDNETWORK.INP_READ` | `text`: Input text in file units; supported junction, reservoir, tank, pipe and options sections.; `tables`: [junctions,reservoirs,tanks,pipes] integer capacities, each 0..16777216, dimensionless. | `inp::inp_read` |
| `FLUIDNETWORK.FLOW_UNIT_FACTOR` | `units`: Integer 0..9: CFS,GPM,MGD,IMGD,AFD,LPS,LPM,MLD,CMH,CMD, dimensionless. | `inp::flow_unit_factor` |
| `FLUIDNETWORK.MANNING_LOSS` | `q`: Finite flow, m^3/s, either sign.; `length`: Finite length > 0, m.; `diameter`: Finite diameter > 0, m.; `n`: Finite Manning coefficient > 0, s/m^(1/3). | `manning::manning_loss` |
| `FLUIDNETWORK.MINOR_LOSS` | `q`: Finite flow, m^3/s, either sign.; `diameter`: Finite diameter > 0, m.; `k`: Finite loss coefficient >= 0, dimensionless. | `minor::minor_loss` |
| `FLUIDNETWORK.PIPE_LOSS` | `law`: [code, viscosity m^2/s]: 0 HazenWilliams, 1 DarcyWeisbach, 2 ChezyManning; viscosity > 0 for 1.; `pipe`: [start,end,length m,diameter m,roughness,minor_loss,open]; length, diameter, roughness > 0, minor_loss >= 0.; `q`: Finite flow, m^3/s, either sign. | `law::pipe_loss` |
| `FLUIDNETWORK.PUMP_CURVE_ONE_POINT` | `flow`: Finite design flow > 0, m^3/s.; `head`: Finite head > 0, m. | `pump::pump_curve_one_point` |
| `FLUIDNETWORK.PUMP_CURVE_THREE_POINTS` | `points`: Three (flow m^3/s, head m) pairs: q0=0<q1<q2, h0>h1>h2>=0. | `pump::pump_curve_three_points` |
| `FLUIDNETWORK.PUMP_GAIN` | `curve`: Finite [h0>0,r>=0,c>0] pump curve, m and m/(m^3/s)^c.; `speed`: Finite relative speed > 0, dimensionless.; `q`: Finite flow >= 0, m^3/s. | `pump::pump_gain` |
| `FLUIDNETWORK.PUMP_FLOW_AT_HEAD` | `curve`: Finite [h0>0,r>0,c>0] pump curve, m and m/(m^3/s)^c.; `speed`: Finite relative speed > 0, dimensionless.; `head`: Finite head >= 0 and below shutoff, m. | `pump::pump_flow_at_head` |
| `FLUIDNETWORK.TANK_AREA` | `tank`: [elevation,init,min,max,diameter] m, finite; 0<=min<=init<=max, diameter>0. | `tank::tank_area` |
| `FLUIDNETWORK.TANK_VOLUME` | `tank`: [elevation,init,min,max,diameter] m, finite; 0<=min<=init<=max, diameter>0.; `level`: Finite level within tank limits, m. | `tank::tank_volume` |
| `FLUIDNETWORK.TANK_STEP` | `tank`: [elevation,init,min,max,diameter] m, finite; 0<=min<=init<=max, diameter>0.; `level`: Finite level within tank limits, m.; `inflow`: Finite inflow, m^3/s, either sign.; `dt`: Finite time step > 0, s. | `tank::tank_step` |
| `FLUIDNETWORK.PATTERN_FACTOR` | `factors`: Nonempty range of finite dimensionless factors >= 0.; `step`: Finite pattern step > 0, s.; `time`: Finite time >= 0, s. | `tank::pattern_factor` |
| `FLUIDNETWORK.CURVE_TANK_VOLUME` | `curve`: At least two (level m, volume m^3) pairs, finite, nonnegative and strictly increasing.; `level`: Finite level within tank limits, m. | `tank::curve_tank_volume` |
| `FLUIDNETWORK.CURVE_TANK_LEVEL` | `curve`: At least two (level m, volume m^3) pairs, finite, nonnegative and strictly increasing.; `volume`: Finite volume within curve limits, m^3. | `tank::curve_tank_level` |
| `FLUIDNETWORK.TANK_FILL_TIME` | `tank`: [elevation,init,min,max,diameter] m, finite; 0<=min<=init<=max, diameter>0.; `level`: Finite level within tank limits, m.; `inflow`: Finite inflow, m^3/s; sign selects the limit; zero gives NoValue. | `tank::tank_fill_time` |
| `FLUIDNETWORK.CURVE_TANK_FILL_TIME` | `curve`: At least two (level m, volume m^3) pairs, finite, nonnegative and strictly increasing.; `level`: Finite level within tank limits, m.; `inflow`: Finite inflow, m^3/s; sign selects the limit; zero gives NoValue. | `tank::curve_tank_fill_time` |
| `FLUIDNETWORK.CURVE_TANK_STEP` | `curve`: At least two (level m, volume m^3) pairs, finite, nonnegative and strictly increasing.; `level`: Finite level within tank limits, m.; `inflow`: Finite inflow, m^3/s, either sign.; `dt`: Finite time step > 0, s. | `tank::curve_tank_step` |
| `FLUIDNETWORK.EPS_RUN` | `model`: Counted junction, reservoir, tank, pipe records, law, counted pattern, pattern_step s, hydraulic_step s > 0, steps integer >= 1.; `options`: [tolerance, max_iterations], dimensionless, finite > 0; iterations whole <= 16777216.; `buffers`: Counted work, junction and fixed records; sizes >= work_len, nj and nr+nt.; `results`: Counted heads (m), counted flows (m^3/s), remaining levels (m); sizes steps*nj, steps*np, (steps+1)*nt. | `eps::eps_run` |

| Row result | Spill columns and units |
|---|---|
| EMITTER_FLOW, PRESSURE_DEMAND | flow (m^3/s), pressure derivative (m^3/s/m) |
| DARCY_WEISBACH_LOSS, HAZEN_WILLIAMS_LOSS, MANNING_LOSS, MINOR_LOSS, PIPE_LOSS | head loss (m), flow derivative (s/m^2) |
| COLEBROOK_FRICTION_FACTOR | factor, Reynolds derivative (dimensionless) |
| PUMP_CURVE_ONE_POINT, PUMP_CURVE_THREE_POINTS | h0 (m), r (m/(m^3/s)^c), c (dimensionless) |
| PUMP_GAIN | gain (m), flow derivative (s/m^2) |
| PUMP_FLOW_AT_HEAD | flow (m^3/s), head derivative (m^2/s) |
| INP_COUNTS | junctions, reservoirs, tanks, pipes (counts) |

For the advanced range arguments, the layouts follow [the wasm slots](wasm.md):
`net` consists of counted junction, fixed-head and pipe records. A count is the
first value, followed by that many records. Junction records are (elevation m,
demand m^3/s); fixed-head records contain head m; pipe records are (start, end,
length m, diameter m, roughness, minor_loss, open). Node indices start at zero,
junctions first and fixed-head nodes after them. `open` is 0 or 1. Roughness is C
for Hazen-Williams, absolute roughness m for Darcy-Weisbach, or Manning n in
s/m^(1/3). `law` is (code, viscosity m^2/s). The codes are 0 Hazen-Williams,
1 Darcy-Weisbach and 2 Manning. Network pipes have positive length, diameter and
roughness, and nonnegative minor-loss coefficients.

`EPS_RUN` uses counted junction, reservoir, tank and pipe records, then law,
counted pattern factors, pattern_step, hydraulic_step and steps. Tank records
are (elevation, init, min, max, diameter), all in m. Its buffers are counted
scratch values, junction records and fixed-head records. Results storage is
counted heads, counted flows and remaining levels; the returned column contains
heads, flows and levels in step order. `INP_READ` returns ID byte-offset/length
pairs and numeric records per table, followed by units and headloss codes; it
retains file units. `LDLT_SOLVE` returns the overwritten matrix, then the solution.

`gga::gga_solve` needs a loss callback and has no Excel form. The wasm wrapper's
`load(..., { hostCall })` callback hook is also unavailable in worksheet formulas.
Use the JavaScript wrapper for callbacks; `EPS_RUN` uses its supplied pipe law.

## Errors

| Failure from the wrapper | Cell |
|---|---|
| `invalid_input` (invalid argument), `no_value` (no finite result) | `#NUM!` |
| Other `FluidNetworkError` codes, including `singular`, `no_convergence`, `parse` and `bad_call` | `#VALUE!` |

The shared runtime creates `CustomFunctions.Error` with the original error
message. Hover over an error cell to read the code, numeric status, input name
and reason when present. `#N/A` has a runtime registration mapping, but the
current dispatcher emits no `#N/A`. Errors outside `FluidNetworkError`, such as
module initialization failures or wasm traps, propagate to the host.

## How it works

The manifest uses a long-lived shared runtime page,
`excel/src/functions.html`. The page loads Office.js and `register.js`.
After `Office.onReady`, registration fetches the wasm bytes, calls `load`, sets
the engine and error factory, and associates every function ID. The generated
`excel/generated/functions.json` supplies descriptions, parameter types and
spill shapes from JSDoc in `excel/src/functions.ts`.

The functions call the local JavaScript wrapper's `f64` methods. The Rust wasm
crate calls the hydraulic core and returns results and error details. No
hydraulic formula is calculated in Office.js. The build emits JavaScript with
rewritten relative imports and copies metadata, manifest, page, wrapper and the
wasm module when available. A build that reports a missing wasm module cannot
calculate worksheet results until that module is provided.

## Build and sideload

Owner steps (not run by the gate):

1. Install the wasm target and build the release module as in [the wasm guide](wasm.md).
   Copy `target/wasm32-unknown-unknown/release/ricemath_fluid_network_wasm.wasm`
   to `target/wasm/ricemath_fluid_network_wasm.wasm`, creating that directory first.
   The gate prepares this copy when its wasm prerequisites are available.
2. Install the host tools below, put their `node_modules/.bin` directory on PATH,
   then run from the repository root:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, with
   a certificate trusted by the Excel host. Keep the emitted directory structure.
   The manifest URLs are sideload placeholders, not a published service.
4. In an Excel host with custom functions and shared runtime support, choose
   Insert > Add-ins > Upload My Add-in and select the built
   `target/excel/dist/excel/manifest.xml`. Keep the HTTPS server running while
   using formulas.
5. The online `office-addin-manifest validate` check is an owner check, separate
   from the offline manifest checks in the gate. Run it with the built manifest
   before distribution. Publication remains an owner decision.

## Lint and tests

Install the host tools once (owner step, never run by the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` may select a different host prefix. There are no runtime
npm dependencies. TypeScript is erasable and follows strict type checking.
Lint exceptions must use `// eslint-disable-next-line <rule> -- <reason>`.

`tools/gate.sh` runs these Excel steps:

- Check that `functions.json` matches the JSDoc.
- Run `tsc --strict --noEmit` for the source and, with Node types available, tests.
- Check exception syntax, run typescript-eslint strict rules on source and tests,
  and run `prettier --check excel`.
- Check the manifest's XML, namespace, version and resource paths offline.
- Run every `excel/tests/*.test.ts` under Node with `--experimental-strip-types`,
  using `RICEMATH_FLUID_NETWORK_WASM` and `RICEMATH_FLUID_NETWORK_RESULTS` from
  the wasm gate build and native fixture replay. No Excel installation is needed.
- Build the add-in at `target/excel/dist`.

Missing host tools or the wasm target produce `SKIPPED` messages. A complete
local check needs Node 22, the wasm Rust target, and the host tools. The gate
does not install npm packages or run online manifest validation. The Node tests
check dispatch, metadata, runtime registration, build layout, fixture replay and
this guide. Each new documentation test runs in under one minute.

## Example

These are synthetic example inputs, not network design recommendations. Numeric
results print with 12 significant digits. A row result spills into columns;
`|` separates those columns below. Error text after the cell code represents the
hover message. The Node example uses the same worksheet functions and error
mapping without Excel.

Run from the repository root after building the wasm module:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_fluid_network_wasm.wasm
```

`excel/tests/docs.test.ts` checks every output line, reports the physical document
line on a mismatch, checks the source block verbatim and requires every metadata
ID in the function table. It also proves that a changed output line is rejected.

<!-- expected output of excel/examples/example.ts -->
```text
Formula => Cell values (spill columns separated by |)
=FLUIDNETWORK.REYNOLDS(0.1,0.2,0.000001) => 636619.772368
=FLUIDNETWORK.HAZEN_WILLIAMS_LOSS(0.1,1000,0.3,130) => 6.43257903484 | 119.121833978
=FLUIDNETWORK.EMITTER_FLOW(0.001,0.5,20) => 0.00447213595500 | 0.000111803398875
=FLUIDNETWORK.PUMP_CURVE_ONE_POINT(0.1,50) => 66.6666666667 | 1666.66666667 | 2.00000000000
=FLUIDNETWORK.TANK_AREA({0,1,0,5,2}) => 3.14159265359
=FLUIDNETWORK.REYNOLDS(0.1,0,0.000001) => #NUM!: invalid_input (513): diameter: must be finite and greater than 0
=FLUIDNETWORK.LDLT_SOLVE({0},{1}) => #VALUE!: singular (2): junction: junction has no path to a fixed-head node
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/fluid-network.js";
import { setEngine } from "../src/engine.ts";
import {
  emitter_flow,
  hazen_williams_loss,
  ldlt_solve,
  pump_curve_one_point,
  reynolds,
  tank_area,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts module.wasm");
setEngine(await load(await readFile(path)));

type Cell = number | number[][];
function display(formula: string, calculate: () => Cell): void {
  try {
    const value = calculate();
    const text =
      typeof value === "number"
        ? value.toPrecision(12)
        : value
            .map((row: number[]): string =>
              row.map((n: number): string => n.toPrecision(12)).join(" | "),
            )
            .join("; ");
    console.log(`${formula} => ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} => ${error.message}`);
  }
}

console.log("Formula => Cell values (spill columns separated by |)");
display("=FLUIDNETWORK.REYNOLDS(0.1,0.2,0.000001)", (): Cell => reynolds(0.1, 0.2, 0.000001));
display("=FLUIDNETWORK.HAZEN_WILLIAMS_LOSS(0.1,1000,0.3,130)", (): Cell =>
  hazen_williams_loss(0.1, 1000, 0.3, 130),
);
display("=FLUIDNETWORK.EMITTER_FLOW(0.001,0.5,20)", (): Cell => emitter_flow(0.001, 0.5, 20));
display("=FLUIDNETWORK.PUMP_CURVE_ONE_POINT(0.1,50)", (): Cell => pump_curve_one_point(0.1, 50));
display("=FLUIDNETWORK.TANK_AREA({0,1,0,5,2})", (): Cell => tank_area([[0, 1, 0, 5, 2]]));
display("=FLUIDNETWORK.REYNOLDS(0.1,0,0.000001)", (): Cell => reynolds(0.1, 0, 0.000001));
display("=FLUIDNETWORK.LDLT_SOLVE({0},{1})", (): Cell => ldlt_solve([[0]], [[1]]));
```
