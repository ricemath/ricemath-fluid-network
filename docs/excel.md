# ricemath-fluid-network, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. Engineers use it to check a pipe plan before they build it. Developers use it to put these calculations in their own programs. For example, you give it a pipe that is 100 m long and 0.2 m wide, and a flow of 0.05 m^3/s. It tells you how much pressure the water loses in that pipe.

## Install

The Excel code is in this repository. It is not in a package registry or in AppSource. There are two ways to use it:

- **Office add-in** (this page): works in Excel for the web, Mac and Windows when the host has custom functions and a shared runtime. It uses WebAssembly. Choose it when you do not use Windows desktop only.
- **XLL add-in** ([docs/excel-xll.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel-xll.md)): for 64-bit Excel for Windows only. It needs no web server and can be faster on large sheets. Choose it for Windows desktop. Load only one of the two, because both register the names `FLUIDNETWORK.<NAME>`.

For the XLL, follow the install steps in [docs/excel-xll.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel-xll.md). For the Office add-in, use the build steps below. Do these steps by hand on your computer:

Install the host tools once:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

2. Install the host tools above, put their `node_modules/.bin` directory on PATH,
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
5. The online `office-addin-manifest validate` check is a check that you can run.
   Run it with the built manifest before distribution.

No import line is needed. After the add-in loads, type a formula that starts with `=FLUIDNETWORK.` in a cell. Some Excel installs use semicolons in place of commas between arguments.

## Quick start

Type this in a cell. Excel shows the result in the cell:

```text
=FLUIDNETWORK.REYNOLDS(0.1,0.2,0.000001)
```

The cell shows `636619.772368`. A formula that gives a row of values, such as `=FLUIDNETWORK.HAZEN_WILLIAMS_LOSS(0.1,1000,0.3,130)`, fills the cells to the right. Keep those cells empty. A wrong input gives a cell error, for example `=FLUIDNETWORK.REYNOLDS(0.1,0,0.000001)` shows `#NUM!`. The Node program below runs the same functions without Excel. It prints seven lines: five results and two errors. It runs from the repository root after you build the wasm module:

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
| `FLUIDNETWORK.NODE_MIX` | flows, concs | [NODE_MIX](#node_mix) |
| `FLUIDNETWORK.TANK_FIFO_OUTFLOW` | volumes, concs, out_volume | [TANK_FIFO_OUTFLOW](#tank_fifo_outflow) |
| `FLUIDNETWORK.TANK_LIFO_OUTFLOW` | volumes, concs, out_volume | [TANK_LIFO_OUTFLOW](#tank_lifo_outflow) |
| `FLUIDNETWORK.EVENT_STEP` | dt, event, has_event | [EVENT_STEP](#event_step) |
| `FLUIDNETWORK.INP_CURVE_READ` | text, id, capacity | [INP_CURVE_READ](#inp_curve_read) |
| `FLUIDNETWORK.INP_PATTERN_READ` | text, id, capacity | [INP_PATTERN_READ](#inp_pattern_read) |
| `FLUIDNETWORK.INP_PUMP_READ` | text, index | [INP_PUMP_READ](#inp_pump_read) |
| `FLUIDNETWORK.INP_VALVE_READ` | text, index | [INP_VALVE_READ](#inp_valve_read) |
| `FLUIDNETWORK.INP_WRITE` | text | [INP_WRITE](#inp_write) |
| `FLUIDNETWORK.BULK_DECAY` | c0, k, time | [BULK_DECAY](#bulk_decay) |
| `FLUIDNETWORK.WALL_RATE_FIRST_ORDER` | kw, kf, radius | [WALL_RATE_FIRST_ORDER](#wall_rate_first_order) |
| `FLUIDNETWORK.PIPE_TRAVEL_TIME` | length, diameter, flow | [PIPE_TRAVEL_TIME](#pipe_travel_time) |
| `FLUIDNETWORK.PIPE_STEP_OUTLET_LAG` | c_old, c_new, k, travel_time, time | [PIPE_STEP_OUTLET_LAG](#pipe_step_outlet_lag) |
| `FLUIDNETWORK.TANK_CMIX_STEP` | volume, conc, c_in, inflow, outflow, dt | [TANK_CMIX_STEP](#tank_cmix_step) |
| `FLUIDNETWORK.TANK_EVENT_TIME_LIN` | tank, level, target, inflow | [TANK_EVENT_TIME_LIN](#tank_event_time_lin) |
| `FLUIDNETWORK.CURVE_TANK_EVENT_TIME_LIN` | curve, level, target, inflow | [CURVE_TANK_EVENT_TIME_LIN](#curve_tank_event_time_lin) |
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
| `FLUIDNETWORK.EPS_RUN_CURVE_EULER` | model, curves, options, buffers, results | [EPS_RUN_CURVE_EULER](#eps_run_curve_euler) |
| `FLUIDNETWORK.EPS_RUN_CURVE_TRAP` | model, curves, options, buffers, results | [EPS_RUN_CURVE_TRAP](#eps_run_curve_trap) |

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
- **Errors:** `coefficient` is not finite or is below 0. It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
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
| `exponent` | number (cell or constant) | none | power for the range between the two limits, no unit | Finite and more than 0. |

- **Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A row of values spills into the cells to the right.
- **Errors:** `required` is not finite or is below 0. It also fails when a pressure is not finite, when `p_required` is not more than `p_min`, when `exponent` is not finite or is not more than 0, or when a result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.PRESSURE_DEMAND(0.02,0,20,15,0.5) => 0.0173205080757 | 0.000577350269190
```

- **Method:** Between the two limits the flow is the full demand times a power of the share of the pressure range.

### `LDLT_SOLVE`

- **In plain words:** Solves the linear equations A x = b for a symmetric matrix A. Use it for small systems.

- **Call:** `=FLUIDNETWORK.LDLT_SOLVE(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range | see meaning | the matrix, row by row, in one list | At least n*n values; only the lower triangle is read. Finite. |
| `b` | range | see meaning | the right-hand side, n values | Finite. |

- **Result:** The overwritten matrix and the solution, as copies. The inputs do not change. A row of values spills into the cells to the right.
- **Errors:** The matrix has no solution (singular), or a value is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The LDL^T factorisation of a symmetric matrix.

### `WORK_LEN`

- **In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

- **Call:** `=FLUIDNETWORK.WORK_LEN(junctions, pipes)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `junctions` | whole number | junctions | the number of junctions | A count, 0 or more. |
| `pipes` | whole number | pipes | the number of pipes | A count, 0 or more. Keep both counts small enough that the result fits in the integer type. |

- **Result:** The length of the work buffer, as a count of values. A row of values spills into the cells to the right.
- **Errors:** It never fails. It does not check the counts. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.WORK_LEN(10,12) => 134.000000000
```

- **Method:** The number of junctions squared, plus the number of junctions, plus two times the number of pipes.

### `CHECK_SLICES`

- **In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

- **Call:** `=FLUIDNETWORK.CHECK_SLICES(net, work, heads, flows)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | range | see meaning | the network | Only the counts of junctions and pipes are used. |
| `work` | range | see meaning | the work buffer | It holds at least `work_len` values. A longer buffer is fine. |
| `heads` | range | see meaning | one value for each junction | Fixed-head nodes are not counted. |
| `flows` | range | see meaning | one value for each pipe | Closed pipes are counted. |

- **Result:** Nothing, when all sizes are right. A row of values spills into the cells to the right.
- **Errors:** `work` is shorter than `work_len`, `heads` does not have one value for each junction, or `flows` does not have one value for each pipe. It checks them in this order. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** It compares the lengths of the buffers with the counts of the network.

### `REYNOLDS`

- **In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

- **Call:** `=FLUIDNETWORK.REYNOLDS(q, diameter, viscosity)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number (cell or constant) | m^3/s | flow in m^3/s | Finite. The sign is ignored. |
| `diameter` | number (cell or constant) | m | inside diameter in m | Finite and more than 0. |
| `viscosity` | number (cell or constant) | m^2/s | kinematic viscosity of the water in m^2/s | Finite and more than 0. Do not give dynamic viscosity. |

- **Result:** The Reynolds number, no unit. A row of values spills into the cells to the right.
- **Errors:** `q` is not finite. It also fails when `diameter` or `viscosity` is not finite or is not more than 0, or when the result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.REYNOLDS(0.1,0.2,0.000001) => 636619.772368
```

- **Method:** Flow speed times diameter, divided by the viscosity.

### `DARCY_FRICTION_FACTOR`

- **In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

- **Call:** `=FLUIDNETWORK.DARCY_FRICTION_FACTOR(re, rel_roughness)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number (cell or constant) | none | Reynolds number, no unit | Finite and more than 0. |
| `rel_roughness` | number (cell or constant) | none | wall roughness divided by diameter, no unit | Finite and 0 or more. Do not give the roughness in m. |

- **Result:** The Darcy friction factor, no unit. A row of values spills into the cells to the right.
- **Errors:** `re` is not finite or is not more than 0. It also fails when `rel_roughness` is not finite or is below 0, or when the result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.DARCY_FRICTION_FACTOR(100000,0.001) => 0.0223424121640
```

- **Method:** A straight formula for smooth flow, the Swamee-Jain formula for turbulent flow, and a smooth blend between them.

### `DARCY_WEISBACH_LOSS`

- **In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

- **Call:** `=FLUIDNETWORK.DARCY_WEISBACH_LOSS(q, length, diameter, roughness, viscosity)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number (cell or constant) | m^3/s | flow in m^3/s | Finite. |
| `length` | number (cell or constant) | m | pipe length in m | Finite and more than 0. |
| `diameter` | number (cell or constant) | m | inside diameter in m | Finite and more than 0. |
| `roughness` | number (cell or constant) | m | wall roughness in m | Finite and 0 or more. Do not give mm or a relative value. |
| `viscosity` | number (cell or constant) | m^2/s | kinematic viscosity in m^2/s | Finite and more than 0. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. A row of values spills into the cells to the right.
- **Errors:** `q` is not finite. It also fails when `length`, `diameter` or `viscosity` is not finite or is not more than 0, when `roughness` is not finite or is below 0, or when a result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.DARCY_WEISBACH_LOSS(0.05,100,0.2,0.0001,0.000001) => 1.17871477778 | 45.5477605351
```

- **Method:** The Darcy-Weisbach formula with the friction factor of `darcy_friction_factor`.

### `COLEBROOK_FRICTION_FACTOR`

- **In plain words:** Gives the Darcy friction factor of a pipe in turbulent flow, with its slope. Use it when you want the Colebrook-White value.

- **Call:** `=FLUIDNETWORK.COLEBROOK_FRICTION_FACTOR(re, rel_roughness)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number (cell or constant) | none | Reynolds number, no unit | Finite and 4000 or more. |
| `rel_roughness` | number (cell or constant) | none | wall roughness divided by diameter, no unit | Finite, from 0 to 1. |

- **Result:** A pair `[f, df/dRe]`: the friction factor and its slope. Neither has a unit. A row of values spills into the cells to the right.
- **Errors:** `re` or `rel_roughness` is not finite or is out of range, or a result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.COLEBROOK_FRICTION_FACTOR(100000,0.001) => 0.0221745359445 | -2.09904404115e-8
```

- **Method:** The Colebrook-White equation for the friction factor.

### `CHURCHILL_FRICTION_FACTOR`

- **In plain words:** Gives the Darcy friction factor of a pipe from one formula that is good for smooth flow, turbulent flow and the range between.

- **Call:** `=FLUIDNETWORK.CHURCHILL_FRICTION_FACTOR(re, rel_roughness)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number (cell or constant) | none | Reynolds number, no unit | Finite and more than 0. |
| `rel_roughness` | number (cell or constant) | none | wall roughness divided by diameter, no unit | Finite, from 0 to 1. |

- **Result:** The friction factor, no unit. A row of values spills into the cells to the right.
- **Errors:** `re` or `rel_roughness` is not finite or is out of range, or the result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.CHURCHILL_FRICTION_FACTOR(100000,0.001) => 0.0223432355077
```

- **Method:** The Churchill equation for the friction factor.

### `HAALAND_FRICTION_FACTOR`

- **In plain words:** Gives the Darcy friction factor of a pipe from a short formula that needs no repeated steps.

- **Call:** `=FLUIDNETWORK.HAALAND_FRICTION_FACTOR(re, rel_roughness)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number (cell or constant) | none | Reynolds number, no unit | Finite and more than 0. |
| `rel_roughness` | number (cell or constant) | none | wall roughness divided by diameter, no unit | Finite, from 0 to 1. |

- **Result:** The friction factor, no unit. A row of values spills into the cells to the right.
- **Errors:** `re` or `rel_roughness` is not finite or is out of range, or the result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.HAALAND_FRICTION_FACTOR(100000,0.001) => 0.0219662140141
```

- **Method:** The Haaland equation for the friction factor.

### `HAZEN_WILLIAMS_RESISTANCE`

- **In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

- **Call:** `=FLUIDNETWORK.HAZEN_WILLIAMS_RESISTANCE(length, diameter, c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number (cell or constant) | m | pipe length in m | Finite and more than 0. |
| `diameter` | number (cell or constant) | m | inside diameter in m | Finite and more than 0. |
| `c` | number (cell or constant) | none | Hazen-Williams roughness number, no unit | Finite and more than 0. |

- **Result:** The resistance `r`, so that the loss is `r` times the flow to a power. A row of values spills into the cells to the right.
- **Errors:** `length`, `diameter` or `c` is not finite or is not more than 0. It also fails when the result is too large for the number type (this can happen in `f32` for a very small pipe). The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.HAZEN_WILLIAMS_RESISTANCE(100,0.2,130) => 329.508508531
```

- **Method:** One formula with the Hazen-Williams constant and the pipe size.

### `HAZEN_WILLIAMS_LOSS`

- **In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

- **Call:** `=FLUIDNETWORK.HAZEN_WILLIAMS_LOSS(q, length, diameter, c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number (cell or constant) | m^3/s | flow in m^3/s | Finite. A negative value means the water flows the other way. |
| `length` | number (cell or constant) | m | pipe length in m | Finite and more than 0. |
| `diameter` | number (cell or constant) | m | inside diameter in m | Finite and more than 0. Do not give mm. |
| `c` | number (cell or constant) | none | Hazen-Williams roughness number, no unit | Finite and more than 0. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope (never below 0). A row of values spills into the cells to the right.
- **Errors:** `q` is not finite. It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite in the number type. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.HAZEN_WILLIAMS_LOSS(0.1,100,0.2,130) => 4.63462693754 | 85.8264247692
```

- **Method:** The Hazen-Williams power law of the flow, with its exact slope.

### `HAZEN_WILLIAMS_LOSS_RHW`

- **In plain words:** Tells you how much head the water loses in a pipe at a given flow, with the rounded form of the Hazen-Williams law. The rounded form has a smooth slope near zero flow.

- **Call:** `=FLUIDNETWORK.HAZEN_WILLIAMS_LOSS_RHW(q, length, diameter, c)`
- **Inputs:** The same as `HAZEN_WILLIAMS_LOSS`: `q` (m^3/s, finite), `length` (m, more than 0), `diameter` (m, more than 0), `c` (no unit, more than 0).
- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. A row of values spills into the cells to the right.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Method:** The rounded Hazen-Williams law of the flow, with its slope. The result is the same as the Rust function `hazen_williams_loss_rhw`.

### `DARCY_WEISBACH_LOSS_CW`

- **In plain words:** Tells you how much head the water loses in a pipe at a given flow, with the Colebrook-White friction law. It uses a laminar law at low flow and blends to Colebrook-White at high flow.

- **Call:** `=FLUIDNETWORK.DARCY_WEISBACH_LOSS_CW(q, length, diameter, roughness, viscosity)`
- **Inputs:** The same as `DARCY_WEISBACH_LOSS`: `q` (m^3/s), `length` (m), `diameter` (m), `roughness` (m), `viscosity` (m^2/s).
- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. A row of values spills into the cells to the right.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Method:** Laminar below Reynolds number 2000, a linear blend to 4000, Colebrook-White above. The result is the same as the Rust function `darcy_weisbach_loss_cw`.

### `INP_COUNTS`

- **In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

- **Call:** `=FLUIDNETWORK.INP_COUNTS(text)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | text or range of bytes | see meaning | the file content as UTF-8 text | It is not a path. |

- **Result:** The number of junctions, reservoirs, tanks and pipes. A row of values spills into the cells to the right.
- **Errors:** A section header is bad, or a data line comes before any section. It does not check the numbers. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** It scans the lines of the core sections and counts the data lines.

### `EPS_RUN_CURVE_EULER`

- **In plain words:** Runs a network through time when the tanks do not have a constant area. Each tank has a table of level and volume. It moves each tank level with the explicit Euler step.

- **Call:** `=FLUIDNETWORK.EPS_RUN_CURVE_EULER(model, curves, options, buffers, results)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | range | see meaning | as for `EPS_RUN` | Times in s, levels and heads in m, flows in m^3/s. |
| `curves` | range | m, m^3 | the count of tanks, the point count of each tank, then all pairs of level and volume | One curve for each tank; 0 points means a cylinder tank. |
| `options` | range, 2 cells | see meaning | as for `gga_solve` | none |
| `buffers` | range | arguments | as for `EPS_RUN` | none |
| `results` | range | arguments | as for `EPS_RUN` | none |

- **Result:** The heads, flows and tank levels for every step. A column of values spills into the cells below.
- **Errors:** A curve is not valid for its tank, or one of the causes of `EPS_RUN`. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** As `EPS_RUN`, with the area of each tank taken from its volume curve.

### `EPS_RUN_CURVE_TRAP`

- **In plain words:** Runs a network through time when the tanks do not have a constant area. Each tank has a table of level and volume. It moves each tank level with the trapezoidal step; it solves twice in each step, and the work list needs the extra junction and pipe values.

- **Call:** `=FLUIDNETWORK.EPS_RUN_CURVE_TRAP(model, curves, options, buffers, results)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | range | see meaning | as for `EPS_RUN` | Times in s, levels and heads in m, flows in m^3/s. |
| `curves` | range | m, m^3 | the count of tanks, the point count of each tank, then all pairs of level and volume | One curve for each tank; 0 points means a cylinder tank. |
| `options` | range, 2 cells | see meaning | as for `gga_solve` | none |
| `buffers` | range | arguments | as for `EPS_RUN` | none |
| `results` | range | arguments | as for `EPS_RUN` | none |

- **Result:** The heads, flows and tank levels for every step. A column of values spills into the cells below.
- **Errors:** A curve is not valid for its tank, or one of the causes of `EPS_RUN`. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** As `EPS_RUN`, with the area of each tank taken from its volume curve.

### `INP_LENGTH_FACTOR`

- **In plain words:** Gives the factor that converts the lengths of an `.inp` file to metres.

- **Call:** `=FLUIDNETWORK.INP_LENGTH_FACTOR(units)`
- **Result:** One number.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `INP_DIAMETER_FACTOR`

- **In plain words:** Gives the factor that converts the pipe diameters of an `.inp` file to metres.

- **Call:** `=FLUIDNETWORK.INP_DIAMETER_FACTOR(units)`
- **Result:** One number.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `INP_TIMES_READ`

- **In plain words:** Reads the times section of a network file: duration, hydraulic step and pattern step, in seconds.

- **Call:** `=FLUIDNETWORK.INP_TIMES_READ(text)`
- **Result:** A row of three values that spills into the cells to the right.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `NODE_MIX`

- **In plain words:** Mixes flows at a node and gives the concentration, weighted by flow.

- **Call:** `=FLUIDNETWORK.NODE_MIX(flows, concs)`
- **Result:** One number.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `TANK_FIFO_OUTFLOW`

- **In plain words:** Gives the concentration of the water that leaves a tank that empties first in, first out.

- **Call:** `=FLUIDNETWORK.TANK_FIFO_OUTFLOW(volumes, concs, out_volume)`
- **Result:** One number.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `TANK_LIFO_OUTFLOW`

- **In plain words:** Gives the concentration of the water that leaves a tank that empties last in, first out.

- **Call:** `=FLUIDNETWORK.TANK_LIFO_OUTFLOW(volumes, concs, out_volume)`
- **Result:** One number.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `EVENT_STEP`

- **In plain words:** Shortens a time step when a tank event comes before the end of the step.

- **Call:** `=FLUIDNETWORK.EVENT_STEP(dt, event, has_event)`
- **Result:** One number.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `INP_CURVE_READ`

- **In plain words:** Reads the points of one curve from the text of a network file.

- **Call:** `=FLUIDNETWORK.INP_CURVE_READ(text, id, capacity)`
- **Result:** Rows [x, y], one for each point, that spill into the neighbour cells.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `INP_PATTERN_READ`

- **In plain words:** Reads the multipliers of one pattern from the text of a network file.

- **Call:** `=FLUIDNETWORK.INP_PATTERN_READ(text, id, capacity)`
- **Result:** A row or a column that spills into the neighbour cells.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `INP_PUMP_READ`

- **In plain words:** Reads one pump from the text of a network file.

- **Call:** `=FLUIDNETWORK.INP_PUMP_READ(text, index)`
- **Result:** A row or a column that spills into the neighbour cells.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `INP_VALVE_READ`

- **In plain words:** Reads one valve from the text of a network file.

- **Call:** `=FLUIDNETWORK.INP_VALVE_READ(text, index)`
- **Result:** A row or a column that spills into the neighbour cells.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `INP_WRITE`

- **In plain words:** Writes the six core sections of a network file as text.

- **Call:** `=FLUIDNETWORK.INP_WRITE(text)`
- **Result:** The text of the sections.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `BULK_DECAY`

- **In plain words:** Gives the concentration after a first-order decay in the water.

- **Call:** `=FLUIDNETWORK.BULK_DECAY(c0, k, time)`
- **Result:** One number.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `WALL_RATE_FIRST_ORDER`

- **In plain words:** Gives the first-order rate of the reaction at the pipe wall, with mass transfer.

- **Call:** `=FLUIDNETWORK.WALL_RATE_FIRST_ORDER(kw, kf, radius)`
- **Result:** One number.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `PIPE_TRAVEL_TIME`

- **In plain words:** Gives the time that the water needs to flow through a pipe.

- **Call:** `=FLUIDNETWORK.PIPE_TRAVEL_TIME(length, diameter, flow)`
- **Result:** One number.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `PIPE_STEP_OUTLET_LAG`

- **In plain words:** Gives the concentration at the pipe outlet after a step change at the inlet.

- **Call:** `=FLUIDNETWORK.PIPE_STEP_OUTLET_LAG(c_old, c_new, k, travel_time, time)`
- **Result:** One number.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `TANK_CMIX_STEP`

- **In plain words:** Gives the concentration of a completely mixed tank after one time step.

- **Call:** `=FLUIDNETWORK.TANK_CMIX_STEP(volume, conc, c_in, inflow, outflow, dt)`
- **Result:** One number.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `TANK_EVENT_TIME_LIN`

- **In plain words:** Gives the time until the level of a tank reaches a target, with a linear change of volume.

- **Call:** `=FLUIDNETWORK.TANK_EVENT_TIME_LIN(tank, level, target, inflow)`
- **Result:** A row or a column that spills into the neighbour cells.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `CURVE_TANK_EVENT_TIME_LIN`

- **In plain words:** Gives the time until the level of a volume-curve tank reaches a target, with a linear change of volume.

- **Call:** `=FLUIDNETWORK.CURVE_TANK_EVENT_TIME_LIN(curve, level, target, inflow)`
- **Result:** A row or a column that spills into the neighbour cells.
- **Errors:** The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md` and `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `INP_READ`

- **In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

- **Call:** `=FLUIDNETWORK.INP_READ(text, tables)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | text or range of bytes | see meaning | the file content as UTF-8 text | none |
| `tables` | range, 4 cells | see meaning | buffers that you own, with the lengths that `inp_counts` gave | Every number in the file must be finite in the number type. |

- **Result:** The ids, junctions, reservoirs, tanks and pipes in your buffers, with the flow unit and the loss formula of the file. The numbers are not converted. The default flow unit is gallons per minute. A row of values spills into the cells to the right.
- **Errors:** A buffer has the wrong length, or the file has a format error. After an error the buffers can hold partial values. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** It reads the lines of each section in turn and fills the buffers.

### `FLOW_UNIT_FACTOR`

- **In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

- **Call:** `=FLUIDNETWORK.FLOW_UNIT_FACTOR(units)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `units` | whole number | see meaning | the flow unit that `inp_read` returned (for example gallons per minute or litres per second) | none |

- **Result:** The factor. Multiply a file flow by it to get m^3/s. A row of values spills into the cells to the right.
- **Errors:** It never fails. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** A fixed table of exact unit definitions.

### `MANNING_LOSS`

- **In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

- **Call:** `=FLUIDNETWORK.MANNING_LOSS(q, length, diameter, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number (cell or constant) | m^3/s | flow in m^3/s | Finite. |
| `length` | number (cell or constant) | m | pipe length in m | Finite and more than 0. |
| `diameter` | number (cell or constant) | m | inside diameter in m | Finite and more than 0. |
| `n` | number (cell or constant) | s/m^(1/3) | Manning roughness in s/m^(1/3) | Finite and more than 0. Do not give a Hazen-Williams C. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. A row of values spills into the cells to the right.
- **Errors:** `q` is not finite. It also fails when `length`, `diameter` or `n` is not finite or is not more than 0, or when a result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.MANNING_LOSS(0.05,100,0.2,0.013) => 2.32398664912 | 92.9594659648
```

- **Method:** The Manning formula for a pipe that is full.

### `HAZEN_WILLIAMS_LOSS_RHW`

- **In plain words:** Tells you how much head the water loses in a full pipe, with the Hazen-Williams C, in a rounded form that stays smooth near zero flow.

- **Call:** `=FLUIDNETWORK.HAZEN_WILLIAMS_LOSS_RHW(q, length, diameter, c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number (cell or constant) | m^3/s | flow in m^3/s | Finite. |
| `length` | number (cell or constant) | m | pipe length in m | Finite and more than 0. |
| `diameter` | number (cell or constant) | m | inside diameter in m | Finite and more than 0. |
| `c` | number (cell or constant) | none | Hazen-Williams coefficient | Finite and more than 0. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. A row of values spills into the cells to the right.
- **Errors:** `q` is not finite. It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The Hazen-Williams power law, rounded near zero flow so that the slope stays finite.

### `DARCY_WEISBACH_LOSS_CW`

- **In plain words:** Tells you how much head the water loses in a full pipe, with the Colebrook-White friction law.

- **Call:** `=FLUIDNETWORK.DARCY_WEISBACH_LOSS_CW(q, length, diameter, roughness, viscosity)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number (cell or constant) | m^3/s | flow in m^3/s | Finite. |
| `length` | number (cell or constant) | m | pipe length in m | Finite and more than 0. |
| `diameter` | number (cell or constant) | m | inside diameter in m | Finite and more than 0. |
| `roughness` | number (cell or constant) | m | absolute wall roughness in m | Finite and 0 or more. |
| `viscosity` | number (cell or constant) | m^2/s | kinematic viscosity in m^2/s | Finite and more than 0. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. A row of values spills into the cells to the right.
- **Errors:** `q` is not finite. It also fails when `length`, `diameter` or `viscosity` is not finite or is not more than 0, when `roughness` is not finite or is less than 0, or when a result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** Laminar flow below Reynolds number 2000, a linear blend up to 4000, and Colebrook-White above.

### `MINOR_LOSS`

- **In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

- **Call:** `=FLUIDNETWORK.MINOR_LOSS(q, diameter, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number (cell or constant) | m^3/s | flow in m^3/s | Finite. |
| `diameter` | number (cell or constant) | m | inside diameter in m | Finite and more than 0. |
| `k` | number (cell or constant) | none | loss coefficient of the fitting, no unit | Finite and 0 or more. It is not a length. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. A row of values spills into the cells to the right.
- **Errors:** `q` is not finite. It also fails when `diameter` is not finite or is not more than 0, when `k` is not finite or is below 0, or when a result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.MINOR_LOSS(0.05,0.2,2) => 0.258297134196 | 10.3318853678
```

- **Method:** The loss is `k` times the velocity head of the flow.

### `PIPE_LOSS`

- **In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

- **Call:** `=FLUIDNETWORK.PIPE_LOSS(law, pipe, q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | range, 2 cells | see meaning | the law to use: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s, more than 0) or Chezy-Manning | none |
| `pipe` | range, 7 cells | see meaning | the pipe data | `length`, `diameter` and `roughness` are finite and more than 0. `minor_loss` is finite and 0 or more. The roughness is a C value, a wall roughness in m or a Manning n, as `law` says. |
| `q` | number (cell or constant) | m^3/s | flow in m^3/s | Finite. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. A row of values spills into the cells to the right.
- **Errors:** The viscosity of the law is not finite or is not more than 0. It also fails when the pipe data are out of range, when `q` is not finite, or when a result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The chosen law gives the main loss. The loss of the fittings is added when `minor_loss` is more than 0.

### `PUMP_CURVE_ONE_POINT`

- **In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

- **Call:** `=FLUIDNETWORK.PUMP_CURVE_ONE_POINT(flow, head)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flow` | number (cell or constant) | m^3/s | design flow in m^3/s | Finite and more than 0. |
| `head` | number (cell or constant) | m | design head in m | Finite and more than 0. |

- **Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2). A row of values spills into the cells to the right.
- **Errors:** `flow` or `head` is not finite or is not more than 0. It also fails when a result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.PUMP_CURVE_ONE_POINT(0.05,50) => 66.6666666667 | 6666.66666667 | 2.00000000000
```

- **Method:** The head at no flow is 4/3 of the design head. The head falls to 0 at twice the design flow.

### `PUMP_CURVE_THREE_POINTS`

- **In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

- **Call:** `=FLUIDNETWORK.PUMP_CURVE_THREE_POINTS(points)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range, 3 rows of 2 | see meaning | three pairs `[flow, head]` | Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0). |

- **Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent. A row of values spills into the cells to the right.
- **Errors:** A value is not finite, the first flow is not 0, the flows do not rise, or the heads do not fall. It also fails when `r` or `c` is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.PUMP_CURVE_THREE_POINTS({0,60;0.05,50;0.1,30}) => 60.0000000000 | 1153.67572738 | 1.58496250072
```

- **Method:** It solves for the drop factor and the exponent so that the curve goes through the three points.

### `PUMP_GAIN`

- **In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

- **Call:** `=FLUIDNETWORK.PUMP_GAIN(curve, speed, q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | range | see meaning | `[h0, r, c]` from a curve function | All values are finite. `h0` is more than 0, `r` is 0 or more and `c` is more than 0. |
| `speed` | number (cell or constant) | none | speed as a ratio of the full speed (1 is full speed), no unit | Finite and more than 0. Do not give rpm. |
| `q` | number (cell or constant) | m^3/s | flow in m^3/s | Finite and 0 or more. |

- **Result:** A pair `[h, dh/dq]`: the head gain in m and its slope (never above 0). A row of values spills into the cells to the right.
- **Errors:** `curve`, `speed` or `q` is out of range. It also fails when a result is not finite (the slope at no flow when `c` is below 1). The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.PUMP_GAIN({60,1000,2},1,0.05) => 57.5000000000 | -100.000000000
```

- **Method:** The curve at full speed, scaled with the pump affinity laws.

### `PUMP_FLOW_AT_HEAD`

- **In plain words:** Gives the flow that a pump delivers at a given head, and the slope. Use it to find where a pump works.

- **Call:** `=FLUIDNETWORK.PUMP_FLOW_AT_HEAD(curve, speed, head)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | range | none | pump curve `[h0, r, c]`: h0 in m, r in m/(m^3/s)^c, c with no unit | Finite. h0, r and c are more than 0. |
| `speed` | number (cell or constant) | none | relative speed, no unit | Finite and more than 0. |
| `head` | number (cell or constant) | m | head in m | Finite, 0 or more and below the shut-off head h0. |

- **Result:** A pair `[q, dq/dhead]`: the flow in m^3/s and its slope. A row of values spills into the cells to the right.
- **Errors:** An input is not finite or is out of range, or the head is not below the shut-off head. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.PUMP_FLOW_AT_HEAD({60,1000,2},1,55) => 0.0707106781187 | -0.00707106781187
```

- **Method:** The pump curve, solved for the flow and scaled by the relative speed.

### `TANK_AREA`

- **In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

- **Call:** `=FLUIDNETWORK.TANK_AREA(tank)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | range, 5 cells | see meaning | the tank data | Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0. |

- **Result:** The area in m^2. A row of values spills into the cells to the right.
- **Errors:** A field of the tank is out of range. It also fails when the area is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.TANK_AREA({0,1,0,5,2}) => 3.14159265359
```

- **Method:** Pi times the diameter squared, divided by 4.

### `TANK_VOLUME`

- **In plain words:** Tells you how much water a round tank holds at a given level.

- **Call:** `=FLUIDNETWORK.TANK_VOLUME(tank, level)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | range, 5 cells | see meaning | the tank data, as for `tank_area` | none |
| `level` | number (cell or constant) | m | water depth above the tank bottom in m | Finite and from `min_level` to `max_level`. |

- **Result:** The volume in m^3. A row of values spills into the cells to the right.
- **Errors:** A field of the tank is out of range. It also fails when `level` is not finite or is outside the limits, or when the volume is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.TANK_VOLUME({0,1,0,5,2},2) => 6.28318530718
```

- **Method:** The area times the level.

### `TANK_STEP`

- **In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

- **Call:** `=FLUIDNETWORK.TANK_STEP(tank, level, inflow, dt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | range, 5 cells | see meaning | the tank data, as for `tank_area` | none |
| `level` | number (cell or constant) | m | the present depth in m | Finite and from `min_level` to `max_level`. |
| `inflow` | number (cell or constant) | m^3/s | net flow into the tank in m^3/s | Finite. A negative value means the tank drains. |
| `dt` | number (cell or constant) | s | time step in s | Finite and more than 0. |

- **Result:** The new level in m. It stays between `min_level` and `max_level`. A row of values spills into the cells to the right.
- **Errors:** A field of the tank is out of range or `level` is out of range. It also fails when `inflow` is not finite, when `dt` is not finite or is not more than 0, or when the level is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.TANK_STEP({0,1,0,5,2},1,0.01,60) => 1.19098593171
```

- **Method:** The level changes by the inflow times `dt`, divided by the area. Then the level is cut to the limits.

### `PATTERN_FACTOR`

- **In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

- **Call:** `=FLUIDNETWORK.PATTERN_FACTOR(factors, step, time)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `factors` | range | none | the pattern, one or more values with no unit | Each value is finite and 0 or more. |
| `step` | number (cell or constant) | s | the time that one value lasts, in s | Finite and more than 0. |
| `time` | number (cell or constant) | s | the time in s | Finite and 0 or more. |

- **Result:** The multiplier, no unit. A row of values spills into the cells to the right.
- **Errors:** `factors` is empty or holds a bad value. It also fails when `step` is not finite or is not more than 0, when `time` is not finite or is below 0, or when the result is not finite. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.PATTERN_FACTOR({1,2,0.5},3600,3600) => 2.00000000000
```

- **Method:** It counts how many steps have passed and takes that value of the list. The list starts again at its end.

### `CURVE_TANK_VOLUME`

- **In plain words:** Gives the water volume of a tank that has a level-volume curve, at a given level.

- **Call:** `=FLUIDNETWORK.CURVE_TANK_VOLUME(curve, level)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | range | m^3 | table of `[level, volume]` rows: level in m, volume in m^3 | At least 2 rows, finite, not negative, rising. |
| `level` | number (cell or constant) | m | water level in m | Finite and inside the curve. |

- **Result:** The volume in m^3. A row of values spills into the cells to the right.
- **Errors:** The curve is not valid, or the level is outside the curve. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** Linear interpolation in the level-volume curve.

### `CURVE_TANK_LEVEL`

- **In plain words:** Gives the water level of a tank that has a level-volume curve, at a given volume.

- **Call:** `=FLUIDNETWORK.CURVE_TANK_LEVEL(curve, volume)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | range | m^3 | table of `[level, volume]` rows: level in m, volume in m^3 | At least 2 rows, finite, not negative, rising. |
| `volume` | number (cell or constant) | m^3 | water volume in m^3 | Finite and inside the curve. |

- **Result:** The level in m. A row of values spills into the cells to the right.
- **Errors:** The curve is not valid, or the volume is outside the curve. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** Linear interpolation in the level-volume curve, read the other way.

### `TANK_FILL_TIME`

- **In plain words:** Gives the time that a tank needs to reach its full level or its empty level at a constant inflow.

- **Call:** `=FLUIDNETWORK.TANK_FILL_TIME(tank, level, inflow)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | range, 5 cells | m | the tank: `elevation`, `init_level`, `min_level`, `max_level` and `diameter`, all in m | Finite. `0 <= min_level <= init_level <= max_level` and `diameter` is more than 0. |
| `level` | number (cell or constant) | m | water level now in m | Finite and between the tank limits. |
| `inflow` | number (cell or constant) | m^3/s | flow into the tank in m^3/s | Finite. A positive value fills the tank; a negative value empties it. |

- **Result:** The time in s to reach the limit level. A row of values spills into the cells to the right.
- **Errors:** The tank or the level is not valid, or `inflow` is 0 (no value). The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**

```text
=FLUIDNETWORK.TANK_FILL_TIME({0,1,0,5,2},1,0.01) => 1256.63706144
```

- **Method:** The volume between the level and the limit, divided by the inflow.

### `CURVE_TANK_FILL_TIME`

- **In plain words:** Gives the time that a tank with a level-volume curve needs to reach its limit level at a constant inflow.

- **Call:** `=FLUIDNETWORK.CURVE_TANK_FILL_TIME(curve, level, inflow)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | range | m^3 | table of `[level, volume]` rows: level in m, volume in m^3 | At least 2 rows, finite, not negative, rising. |
| `level` | number (cell or constant) | m | water level now in m | Finite and inside the curve. |
| `inflow` | number (cell or constant) | m^3/s | flow into the tank in m^3/s | Finite. The sign selects the limit. |

- **Result:** The time in s to reach the limit level. A row of values spills into the cells to the right.
- **Errors:** The curve or the level is not valid, or `inflow` is 0 (no value). The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The volume between the level and the limit, divided by the inflow.

### `CURVE_TANK_STEP`

- **In plain words:** Gives the new water level of a tank with a level-volume curve after one time step.

- **Call:** `=FLUIDNETWORK.CURVE_TANK_STEP(curve, level, inflow, dt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | range | m^3 | table of `[level, volume]` rows: level in m, volume in m^3 | At least 2 rows, finite, not negative, rising. |
| `level` | number (cell or constant) | m | water level now in m | Finite and inside the curve. |
| `inflow` | number (cell or constant) | m^3/s | flow into the tank in m^3/s | Finite. A negative value empties the tank. |
| `dt` | number (cell or constant) | s | time step in s | Finite and more than 0. |

- **Result:** The new level in m. A row of values spills into the cells to the right.
- **Errors:** The curve or the level is not valid, or `dt` is not more than 0. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** The volume changes by inflow times time; the level is read from the curve.

### `EPS_RUN`

- **In plain words:** Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling.

- **Call:** `=FLUIDNETWORK.EPS_RUN(model, options, buffers, results)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | range | see meaning | the network, the tanks, the demand pattern and the steps | Times in s, levels and heads in m, flows in m^3/s. |
| `options` | range, 2 cells | see meaning | as for `gga_solve` | none |
| `buffers` | range | arguments | see the list of arguments | none |
| `results` | number (cell or constant) | arguments | see the list of arguments | none |

- **Result:** The heads, flows and tank levels for every step, in your arrays. A row of values spills into the cells to the right.
- **Errors:** A tank, the network, the pattern, a step, `steps`, the options or a buffer length is not valid. It also fails when the solve of a step fails, or when a time, demand, tank head or inflow is not finite. After an error the arrays hold partial values. The cell shows `#NUM!` when an input is not valid or no finite result exists. It shows `#VALUE!` for other failures. Correct the input.
- **Example:**
  This page shows no printed result for this function. The formula above is the one to type.

- **Method:** For each step it sets the demands from the pattern, solves the network with `gga_solve`, and moves each tank with the rule of `tank_step`.

Not in this language: gga_solve

`gga_solve` needs a loss callback. A worksheet formula cannot give one. Use the JavaScript package for it.

## Errors

| Cell | Cause | What to do |
|---|---|---|
| `#NUM!` | An input is not valid (`invalid_input`), or no finite result exists (`no_value`). | Check the units and the limits in the section of the function. |
| `#VALUE!` | Another failure: `singular`, `no_convergence`, `parse`, `bad_call`. | Check the size and layout of the range arguments. |

Hover over an error cell to read the code, the status, the input name and the reason. Errors outside the library, such as a module that did not load, go to the host.

## Number types

- All calculations use double precision (`f64`). Excel has no single precision here.
- Scalar inputs must be finite numbers. Counts and indices are whole numbers from 0 to 16777216.
- Range arguments are read row by row. A result row spills to the right. A result column spills down.

## Accuracy

The tests run each function through the add-in code and compare the results with the Rust library on the same inputs. The largest difference is zero: the results are the same bit for bit. The cell shows 12 digits only.

The batch functions are in the Rust library only.
Not in this language: batch_kernel, force_scalar_kernel, reynolds_batch, minor_loss_batch

## Uncertainty

Use this section only when you have a standard deviation for each input. Existing formulas do not change: the same name, the same arguments and the same result as before.

One cell holds one number, so the plain name cannot also return a standard deviation. Each function that has measured inputs has a twin with `_U` at the end. Its arguments are the inputs in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0, that is, an exact input.

The result is a row for each output with three cells: the value, the standard deviation (it has the unit of its input; for a temperature it is a difference) and a note. The value has the same bits as the plain result. The note cell is empty, or holds the text `near_limit: <input>` when the nominal value plus or minus 2 standard deviations leaves the range of that input. The result is complete and the text is a warning, not a failure. An output that is not available has `#N/A` in the first two cells and the reason in the note cell. A nominal value outside its range, or a standard deviation that is negative, infinite or not a number, gives the error of [Errors](#errors) with the reason in the text.

Plain call and uncertain call, side by side:

| Plain formula | Formula with standard deviations |
|---|---|
| `=FLUIDNETWORK.REYNOLDS(0.1, 0.2, 0.000001)` | `=FLUIDNETWORK.REYNOLDS_U(0.1, 0.2, 0.000001, 0.002, 0.001, 0.00000001)` |
| `=FLUIDNETWORK.EMITTER_FLOW(0.2, 0.5, 9)` | `=FLUIDNETWORK.EMITTER_FLOW_U(0.2, 0.5, 9, 0.01, 0, 0.5)` |

The first formula spills one row: value, standard deviation, note. The second spills two rows: the flow, then the slope.

| Excel name | Arguments, then one standard deviation for each | Rows |
|---|---|---|
| `FLUIDNETWORK.REYNOLDS_U` | q, diameter, viscosity | value |
| `FLUIDNETWORK.DARCY_FRICTION_FACTOR_U` | re, rel_roughness | value |
| `FLUIDNETWORK.DARCY_WEISBACH_LOSS_U` | q, length, diameter, roughness, viscosity | loss, slope |
| `FLUIDNETWORK.COLEBROOK_FRICTION_FACTOR_U` | re, rel_roughness | factor, derivative |
| `FLUIDNETWORK.CHURCHILL_FRICTION_FACTOR_U` | re, rel_roughness | value |
| `FLUIDNETWORK.HAALAND_FRICTION_FACTOR_U` | re, rel_roughness | value |
| `FLUIDNETWORK.HAZEN_WILLIAMS_RESISTANCE_U` | length, diameter, c | value |
| `FLUIDNETWORK.HAZEN_WILLIAMS_LOSS_U` | q, length, diameter, c | loss, slope |
| `FLUIDNETWORK.HAZEN_WILLIAMS_LOSS_RHW_U` | q, length, diameter, c | loss, slope |
| `FLUIDNETWORK.DARCY_WEISBACH_LOSS_CW_U` | q, length, diameter, roughness, viscosity | loss, slope |
| `FLUIDNETWORK.MANNING_LOSS_U` | q, length, diameter, n | loss, slope |
| `FLUIDNETWORK.MINOR_LOSS_U` | q, diameter, k | loss, slope |
| `FLUIDNETWORK.EMITTER_FLOW_U` | coefficient, exponent, pressure | flow, slope |
| `FLUIDNETWORK.PRESSURE_DEMAND_U` | required, p_min, p_required, pressure, exponent | flow, slope |
| `FLUIDNETWORK.PUMP_CURVE_ONE_POINT_U` | flow, head | h0, r, c |

The XLL add-in has the same twins and also `BULK_DECAY_U`, `PIPE_TRAVEL_TIME_U`, `PIPE_STEP_OUTLET_LAG_U`, `WALL_RATE_FIRST_ORDER_U` and `TANK_CMIX_STEP_U`, with the same arguments and rows; see [the XLL page](excel-xll.md). A function that Excel does not have today has no `_U` twin here: `bulk_decay`, `wall_rate_first_order`, `pipe_travel_time`, `pipe_step_outlet_lag` and `tank_cmix_step`. They are in the Rust library and the other languages.

## Release notes

The newest release is first.

- **Unreleased:** The Office add-in and the XLL add-in, and these pages. They have no package registry and no AppSource entry. Build them from a checkout, as [Install](#install) shows.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-network/issues).

## Technical notes

These notes are for the people who maintain the add-in.


Arguments below appear in formula order. A range is read row by row. A result row spills into adjacent
columns; a result column spills down. Leave those cells empty. `CHECK_SLICES` returns TRUE; `LDLT_SOLVE`,
`INP_READ`, and `EPS_RUN` return columns. The other multi-value results are rows with the order given in the
result table below. Excel installations with different formula separators may need semicolons in place of


| Excel name | Arguments, units and ranges | Rust function |
|---|---|---|
| `FLUIDNETWORK.EMITTER_FLOW` | `coefficient`: Finite coefficient >= 0, m^3/s at 1 m of head; `exponent`: Finite dimensionless exponent > 0; `pressure`: Finite pressure head, m; <= 0 gives zero flow and slope. | `demand::emitter_flow` |
| `FLUIDNETWORK.PRESSURE_DEMAND` | `required`: Finite required flow >= 0, m^3/s; `p_min`: Finite minimum pressure head, m; `p_required`: Finite required pressure head > p_min, m; `pressure`: Finite pressure head, m; `exponent`: Finite dimensionless exponent > 0. | `demand::pressure_demand` |

| `FLUIDNETWORK.LDLT_SOLVE` | `a`: Dimensionless matrix range, row-major; at least n*n values, lower triangle read; `b`: Dimensionless right-hand-side range, n values, read row by row. | `linalg::ldlt_solve` |

For the advanced range arguments, the layouts follow [the wasm slots](wasm.md): `net` consists of counted
junction, fixed-head and pipe records. A count is the first value, followed by that many records. Junction
records are (elevation m, demand m^3/s); fixed-head records contain head m; pipe records are (start, end,
length m, diameter m, roughness, minor_loss, open). Node indices start at zero, junctions first and fixed-head
nodes after them. `open` is 0 or 1. Roughness is C for Hazen-Williams, absolute roughness m for
Darcy-Weisbach, or Manning n in s/m^(1/3). `law` is (code, viscosity m^2/s). The codes are 0 Hazen-Williams, 1
Darcy-Weisbach and 2 Manning. Network pipes have positive length, diameter and roughness, and nonnegative
minor-loss coefficients.

`EPS_RUN` uses counted junction, reservoir, tank and pipe records, then law, counted pattern factors,
pattern_step, hydraulic_step and steps. Tank records are (elevation, init, min, max, diameter), all in m. Its
buffers are counted scratch values, junction records and fixed-head records. Results storage is counted heads,
counted flows and remaining levels; the returned column contains heads, flows and levels in step order.
`INP_READ` returns ID byte-offset/length pairs and numeric records per table, followed by units and headloss
codes; it retains file units. `LDLT_SOLVE` returns the overwritten matrix, then the solution.

`gga::gga_solve` needs a loss callback and has no Excel form. The wasm wrapper's
`load(..., { hostCall })` callback hook is also unavailable in worksheet formulas.
Use the JavaScript wrapper for callbacks; `EPS_RUN` uses its supplied pipe law.

#### How it works


The manifest uses a long-lived shared runtime page, `excel/src/functions.html`. The page loads Office.js and
`register.js`. After `Office.onReady`, registration fetches the wasm bytes, calls `load`, sets the engine and
error factory, and associates every function ID. The generated `excel/generated/functions.json` supplies
descriptions, parameter types and spill shapes from JSDoc in `excel/src/functions.ts`.

Functions call the local JavaScript wrapper's `f64` methods; the Rust wasm crate calls the hydraulic core and
returns results and error details. Office.js calculates no hydraulic formulas. The build rewrites JavaScript
imports and copies metadata, manifest, page, wrapper and the wasm module when available. A build reporting a
missing wasm module needs that module to calculate worksheet results.

### Lint and tests

`RICEMATH_JS_TOOLS` selects an alternative host prefix. There are no runtime npm dependencies.
TypeScript is erasable and strictly checked. Exceptions use `// eslint-disable-next-line <rule> -- <reason>`.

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

Missing host tools or the wasm target produce `SKIPPED` messages. Complete checks need Node 22, the wasm Rust
target and host tools. The gate installs no npm packages and runs no online validation. Node tests check
dispatch, metadata, runtime registration, build layout, fixture replay and this guide. Each new documentation
test runs in under one minute.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
