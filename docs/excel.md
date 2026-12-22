# ricemath-fluid-network, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/bl <<cut 1539 chars by kit>>

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. En <<cut 278 chars by kit>>

## Install

The Excel code is in this repository. It is not in a package registry or in AppSource. There are two ways to use it:

- **Office add-in** (this page): works in Excel for the web, Mac and Windows when the host has custom functions and a shared runtime. It uses WebAssembly. Choose it when you do not use Windows desktop only.
- **XLL add-in** ([docs/excel-xll.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel-xll.md)): for 64-bit Excel for Windows only. It needs no web server and can be faster on large sheets. Choose it for Windows deskt <<cut 84 chars by kit>>

For the XLL, follow the install steps in [docs/excel-xll.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel-xll.md). For the Office add-in, use the build steps below. Owner steps (not run by the gate):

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

No import line is needed. After the add-in loads, type a formula that starts with `=FLUIDNETWORK.` in a cell. Some Excel installs use semicolons in place of commas between arguments.

## Quick start

Type this in a cell. Excel shows the result in the cell:

```text
=FLUIDNETWORK.REYNOLDS(0.1,0.2,0.000001)
```

The cell shows `636619.772368`. A formula that gives a row of values, such as `=FLUIDNETWORK.HAZEN_WILLIAMS_LOSS(0.1,1000,0.3,130)`, fills the cells to the right. Keep those cells empty. A wrong input gives a cell error, for example `=FLUID <<cut 228 chars by kit>>

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_fluid_network_wasm.wasm
```

Synthetic inputs are example data, not network design recommendations. Results print with 12 significant digits; `|` separates spill columns. Text after an error code is the hover message.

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

## Functions

Type the formula in a cell. Click a name to go to its section. All calculations use double precision. Inputs use SI units. A range is read row by row. Scalar inputs must be finite. Counts and indices are whole numbers from 0 to 16777216.

| Excel name | Arguments | Section |
|---|---|---|
| `FLUIDNETWORK.EMITTER_FLOW` | coefficient, exponent, pressure | [EMITTER_FLOW](#emitter_flow) |
| `FLUIDNETWORK.PRESSURE_DEMAND` | required, p_min, p_required, pressure, exponent | [PRESSURE_DEMAND](#pressure_demand) |
| `FLUIDNETWORK.LDLT_SOLVE` | a, b | [LDLT_SOLVE](#ldlt_solve) |
| `FLUIDNETWORK.WORK_LEN` | junctions, pipes | [WORK_LEN](#work_len) |
| `FLUIDNETWORK.CHECK_SLICES` | net, work, heads, flows | [CHECK_SLICES](#check_slices) |
| `FLUIDNETWORK.REYNOLDS` | q, diameter, viscosity | [REYNOLDS](#reynolds) |
| `FLUIDNETWORK.DARCY_FRICTION_FACTOR` | re, rel_roughness | [DARCY_FRICTION_FACTOR](#darcy_friction_factor) |
| `FLUIDNETWORK.DARCY_WEISBACH_LOSS` | q, length, diameter, roughness, viscosity | [DARCY_WEISBACH_LOSS](#darcy_weisbach_loss) |
| `FLUIDNETWORK.COLEBROOK_FRICTION_FACTOR` | re, rel_roughness | [COLEBROOK_FRICTION_FACTOR](#colebrook_friction_factor) |
| `FLUIDNETWORK.CHURCHILL_FRICTION_FACTOR` | re, rel_roughness | [CHURCHILL_FRICTION_FACTOR](#churchill_friction_factor) |
| `FLUIDNETWORK.HAALAND_FRICTION_FACTOR` | re, rel_roughness | [HAALAND_FRICTION_FACTOR](#haaland_friction_factor) |
| `FLUIDNETWORK.HAZEN_WILLIAMS_RESISTANCE` | length, diameter, c | [HAZEN_WILLIAMS_RESISTANCE](#hazen_williams_resistance) |
| `FLUIDNETWORK.HAZEN_WILLIAMS_LOSS` | q, length, diameter, c | [HAZEN_WILLIAMS_LOSS](#hazen_williams_loss) |
| `FLUIDNETWORK.HAZEN_WILLIAMS_LOSS_RHW` | q, length, diameter, c | [HAZEN_WILLIAMS_LOSS_RHW](#hazen_williams_loss_rhw) |
| `FLUIDNETWORK.DARCY_WEISBACH_LOSS_CW` | q, length, diameter, roughness, viscosity | [DARCY_WEISBACH_LOSS_CW](#darcy_weisbach_loss_cw) |
| `FLUIDNETWORK.INP_COUNTS` | text | [INP_COUNTS](#inp_counts) |
| `FLUIDNETWORK.INP_READ` | text, tables | [INP_READ](#inp_read) |
| `FLUIDNETWORK.INP_LENGTH_FACTOR` | units | [INP_LENGTH_FACTOR](#inp_length_factor) |
| `FLUIDNETWORK.INP_DIAMETER_FACTOR` | units | [INP_DIAMETER_FACTOR](#inp_diameter_factor) |
| `FLUIDNETWORK.INP_TIMES_READ` | text | [INP_TIMES_READ](#inp_times_read) |
| `FLUIDNETWORK.FLOW_UNIT_FACTOR` | units | [FLOW_UNIT_FACTOR](#flow_unit_factor) |
| `FLUIDNETWORK.MANNING_LOSS` | q, length, diameter, n | [MANNING_LOSS](#manning_loss) |
| `FLUIDNETWORK.HAZEN_WILLIAMS_LOSS_RHW` | q, length, diameter, c | [HAZEN_WILLIAMS_LOSS_RHW](#hazen_williams_loss_rhw) |
| `FLUIDNETWORK.DARCY_WEISBACH_LOSS_CW` | q, length, diameter, roughness, viscosity | [DARCY_WEISBACH_LOSS_CW](#darcy_weisbach_loss_cw) |
| `FLUIDNETWORK.MINOR_LOSS` | q, diameter, k | [MINOR_LOSS](#minor_loss) |
| `FLUIDNETWORK.PIPE_LOSS` | law, pipe, q | [PIPE_LOSS](#pipe_loss) |
| `FLUIDNETWORK.PUMP_CURVE_ONE_POINT` | flow, head | [PUMP_CURVE_ONE_POINT](#pump_curve_one_point) |
| `FLUIDNETWORK.PUMP_CURVE_THREE_POINTS` | points | [PUMP_CURVE_THREE_POINTS](#pump_curve_three_points) |
| `FLUIDNETWORK.PUMP_GAIN` | curve, speed, q | [PUMP_GAIN](#pump_gain) |
| `FLUIDNETWORK.PUMP_FLOW_AT_HEAD` | curve, speed, head | [PUMP_FLOW_AT_HEAD](#pump_flow_at_head) |
| `FLUIDNETWORK.TANK_AREA` | tank | [TANK_AREA](#tank_area) |
| `FLUIDNETWORK.TANK_VOLUME` | tank, level | [TANK_VOLUME](#tank_volume) |
| `FLUIDNETWORK.TANK_STEP` | tank, level, inflow, dt | [TANK_STEP](#tank_step) |
| `FLUIDNETWORK.PATTERN_FACTOR` | factors, step, time | [PATTERN_FACTOR](#pattern_factor) |
| `FLUIDNETWORK.CURVE_TANK_VOLUME` | curve, level | [CURVE_TANK_VOLUME](#curve_tank_volume) |
| `FLUIDNETWORK.CURVE_TANK_LEVEL` | curve, volume | [CURVE_TANK_LEVEL](#curve_tank_level) |
| `FLUIDNETWORK.TANK_FILL_TIME` | tank, level, inflow | [TANK_FILL_TIME](#tank_fill_time) |
| `FLUIDNETWORK.CURVE_TANK_FILL_TIME` | curve, level, inflow | [CURVE_TANK_FILL_TIME](#curve_tank_fill_time) |
| `FLUIDNETWORK.CURVE_TANK_STEP` | curve, level, inflow, dt | [CURVE_TANK_STEP](#curve_tank_step) |
| `FLUIDNETWORK.EPS_RUN` | model, options, buffers, results | [EPS_RUN](#eps_run) |

### `EMITTER_FLOW`

- **In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

- **Call:** `=FLUIDNETWORK.EMITTER_FLOW(coefficient, exponent, pressure)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coefficient` | number (cell or constant) | see meaning | flow in m^3/s at 1 m of pressure head | Finite and 0 or more. |
| `exponent` | number (cell or constant) | none | power of the pressure, no unit | Finite and more than 0. |
| `pressure` | number (cell or constant) | m | pressure head in m | Finite. Do not give Pa. |

- **Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0. A row of values spills into the cells to the right.
- **Errors:** `coefficient` is not finite or is below 0. It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite. The cell shows `#NUM!` when an input is not valid or  <<cut 82 chars by kit>>
- **Example:**

```text
=FLUIDNETWORK.EMITTER_FLOW(0.5,0.5,20) => 2.23606797750 | 0.0559016994375
```

- **Method:** A power law of the pressure head.

### `PRESSURE_DEMAND`

- **In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

- **Call:** `=FLUIDNETWORK.PRESSURE_DEMAND(required, p_min, p_required, pressure, exponent)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `required` | number (cell or constant) | m^3/s | full demand in m^3/s | Finite and 0 or more. |
| `p_min` | number (cell or constant) | see meaning | pressure head in m at or below which the flow is 0 | Finite. |
| `p_required` | number (cell or constant) | see meaning | pressure head in m at or above which the flow is the full demand | Finite and more than `p_min`. |
| `pressure` | number (cell or constant) | m | the pressure head in m | Finite. It is the fourth argument. |
| `exponent` | number (cell or constant) | none | power for 
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 53460 bytes)
