# Excel XLL

The XLL runs hydraulic functions in Excel through the C library.

## Install

For **64-bit Excel for Windows only**. It is not published and is never code-signed.
The build has no signing step or certificate placeholder.

Do these steps by hand on your computer:

1. Copy `ricemath_fluidnetwork.xll` to a trusted local folder you control.
2. Right-click the downloaded XLL, select **Properties**, tick **Unblock**, then **Apply** and **OK**.
3. Open **File > Options > Add-ins**; choose **Excel Add-ins > Go > Browse**, select the XLL, tick it and select **OK**.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Follow your organization's policy.
5. Load only one FLUIDNETWORK route, then enter an example formula.

## Which route

The main page, with every function, is [docs/excel.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md). The [Office.js add-in](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) supports web, Mac and Windows where its custom functions and shared runtime exist.
The XLL supports Windows desktop without a web server and can be faster on large sheets through native calls.
Both register `FLUIDNETWORK.<ID>`: load only one. The XLL calls the [C library](c-api.md) in `f64`.
Functions compute hydraulic quantities without assessing network adequacy.

## Functions

Arguments use worksheet order; finite numeric inputs, SI units (m, m^3/s, s) unless stated otherwise.
Pressure is head (m), not Pa. Ranges copy row by row; leave spill cells empty (older Excel needs array entry).
C names below omit `rm_fluidnetwork_`.

| Excel name | Arguments with units | C function |
|---|---|---|
| `FLUIDNETWORK.EMITTER_FLOW` | coefficient ((m^3/s)/m^exponent), exponent (dimensionless), pressure head (m) | `emitter_flow` |
| `FLUIDNETWORK.PRESSURE_DEMAND` | required flow (m^3/s), p_min, p_required, pressure (all m), exponent (dimensionless) | `pressure_demand` |
| `FLUIDNETWORK.LDLT_SOLVE` | matrix a, right-hand side b (numeric ranges with consistent units; dimensionless in the harness) | `ldlt_solve` |
| `FLUIDNETWORK.WORK_LEN` | junction count, pipe count (nonnegative integers) | `work_len` |
| `FLUIDNETWORK.CHECK_SLICES` | packed network, work range, heads (m), flows (m^3/s) | `check_slices` |
| `FLUIDNETWORK.REYNOLDS` | q (m^3/s), diameter (m), kinematic viscosity (m^2/s) | `reynolds` |
| `FLUIDNETWORK.DARCY_FRICTION_FACTOR` | Reynolds number, relative roughness (both dimensionless) | `darcy_friction_factor` |
| `FLUIDNETWORK.DARCY_WEISBACH_LOSS` | q (m^3/s), length, diameter, absolute roughness (all m), viscosity (m^2/s) | `darcy_weisbach_loss` |
| `FLUIDNETWORK.COLEBROOK_FRICTION_FACTOR` | Reynolds number, relative roughness (both dimensionless) | `colebrook_friction_factor` |
| `FLUIDNETWORK.CHURCHILL_FRICTION_FACTOR` | Reynolds number, relative roughness (both dimensionless) | `churchill_friction_factor` |
| `FLUIDNETWORK.HAALAND_FRICTION_FACTOR` | Reynolds number, relative roughness (both dimensionless) | `haaland_friction_factor` |
| `FLUIDNETWORK.HAZEN_WILLIAMS_RESISTANCE` | length, diameter (m), C (dimensionless) | `hazen_williams_resistance` |
| `FLUIDNETWORK.HAZEN_WILLIAMS_LOSS` | q (m^3/s), length, diameter (m), C (dimensionless) | `hazen_williams_loss` |
| `FLUIDNETWORK.HAZEN_WILLIAMS_LOSS_RHW` | q (m^3/s), length, diameter (m), C (dimensionless) | `hazen_williams_loss_rhw` |
| `FLUIDNETWORK.DARCY_WEISBACH_LOSS_CW` | q (m^3/s), length, diameter, absolute roughness (all m), viscosity (m^2/s) | `darcy_weisbach_loss_cw` |
| `FLUIDNETWORK.INP_COUNTS` | input text, or range of UTF-8 bytes (integers 0..255) | `inp_counts` |
| `FLUIDNETWORK.INP_READ` | input text or UTF-8 byte range, capacities [junctions,reservoirs,tanks,pipes] (integer counts) | `inp_read` |
| `FLUIDNETWORK.FLOW_UNIT_FACTOR` | flow unit code (integer 0..9 below) | `flow_unit_factor` |
| `FLUIDNETWORK.MANNING_LOSS` | q (m^3/s), length, diameter (m), n (s/m^(1/3)) | `manning_loss` |
| `FLUIDNETWORK.MINOR_LOSS` | q (m^3/s), diameter (m), K (dimensionless) | `minor_loss` |
| `FLUIDNETWORK.PIPE_LOSS` | law [code,viscosity (m^2/s)], pipe record, q (m^3/s) | `pipe_loss` |
| `FLUIDNETWORK.PUMP_CURVE_ONE_POINT` | design flow (m^3/s), design head (m) | `pump_curve_one_point` |
| `FLUIDNETWORK.PUMP_CURVE_THREE_POINTS` | range of three [flow (m^3/s),head (m)] pairs | `pump_curve_three_points` |
| `FLUIDNETWORK.PUMP_GAIN` | curve [h0,r,c], relative speed (dimensionless), q (m^3/s) | `pump_gain` |
| `FLUIDNETWORK.PUMP_FLOW_AT_HEAD` | curve [h0,r,c], relative speed (dimensionless), head (m) | `pump_flow_at_head` |
| `FLUIDNETWORK.TANK_AREA` | tank [elevation,initial,min,max,diameter] (all m) | `tank_area` |
| `FLUIDNETWORK.TANK_VOLUME` | tank, level (m) | `tank_volume` |
| `FLUIDNETWORK.TANK_STEP` | tank, level (m), net inflow (m^3/s), dt (s) | `tank_step` |
| `FLUIDNETWORK.PATTERN_FACTOR` | factor range (dimensionless), step (s), time (s) | `pattern_factor` |
| `FLUIDNETWORK.CURVE_TANK_VOLUME` | range of [level (m),volume (m^3)] pairs, level (m) | `curve_tank_volume` |
| `FLUIDNETWORK.CURVE_TANK_LEVEL` | range of [level (m),volume (m^3)] pairs, volume (m^3) | `curve_tank_level` |
| `FLUIDNETWORK.TANK_FILL_TIME` | tank, level (m), net inflow (m^3/s) | `tank_fill_time` |
| `FLUIDNETWORK.CURVE_TANK_FILL_TIME` | level-volume pairs, level (m), net inflow (m^3/s) | `curve_tank_fill_time` |
| `FLUIDNETWORK.CURVE_TANK_STEP` | level-volume pairs, level (m), net inflow (m^3/s), dt (s) | `curve_tank_step` |
| `FLUIDNETWORK.EPS_RUN` | packed model, options [tolerance,max_iterations], work buffers, result buffers (layouts below) | `eps_run` |
| `FLUIDNETWORK.EPS_RUN_CURVE_EULER` | as `EPS_RUN`; the model ends with one counted table of level (m), volume (m^3) pairs for each tank | `eps_run_curve_euler` |
| `FLUIDNETWORK.EPS_RUN_CURVE_TRAP` | as `EPS_RUN_CURVE_EULER`; work also holds `junctions + pipes` extra values | `eps_run_curve_trap` |
| `FLUIDNETWORK.EVENT_STEP` | step (s), event time (s), has_event (0 or 1) | `event_step` |
| `FLUIDNETWORK.NODE_MIX` | flows range, concentrations range (same length) | `node_mix` |
| `FLUIDNETWORK.TANK_FIFO_OUTFLOW` | volumes range, concentrations range, outflow volume | `tank_fifo_outflow` |
| `FLUIDNETWORK.TANK_LIFO_OUTFLOW` | volumes range, concentrations range, outflow volume | `tank_lifo_outflow` |
| `FLUIDNETWORK.INP_LENGTH_FACTOR` | flow unit code 0 to 9 | `inp_length_factor` |
| `FLUIDNETWORK.INP_DIAMETER_FACTOR` | flow unit code 0 to 9 | `inp_diameter_factor` |
| `FLUIDNETWORK.INP_TIMES_READ` | INP text or byte range | `inp_times_read` |
| `FLUIDNETWORK.INP_PATTERN_READ` | INP text or byte range, pattern ID text | `inp_pattern_read` |
| `FLUIDNETWORK.INP_PUMP_READ` | INP text or byte range, pump index | `inp_pump_read` |
| `FLUIDNETWORK.INP_VALVE_READ` | INP text or byte range, valve index | `inp_valve_read` |
| `FLUIDNETWORK.INP_CONVERT_SI` | table range (layout below), flow unit code 0 to 9 | `inp_convert_si` |
| `FLUIDNETWORK.INP_WRITE` | ID text or byte range, table range with IDs (layout below) | `inp_write` |
| `FLUIDNETWORK.CONTROLS_APPLY_TIME` | elevations, fixed heads, simple controls, rules, link states, previous time, has_previous (0 or 1), time (s) | `controls_apply_time` |
| `FLUIDNETWORK.CONTROLS_APPLY_PRESSURE` | elevations, fixed heads, simple controls, rules, heads (m), link states | `controls_apply_pressure` |
| `FLUIDNETWORK.CONTROLS_APPLY_RULES` | elevations, fixed heads, simple controls, rules, heads (m), link states, time (s) | `controls_apply_rules` |
| `FLUIDNETWORK.TANK_EVENT_TIME_LIN` | tank, level (m), target level (m), net inflow (m^3/s) | `tank_event_time_lin` |
| `FLUIDNETWORK.CURVE_TANK_EVENT_TIME_LIN` | level-volume pairs, level (m), target level (m), net inflow (m^3/s) | `curve_tank_event_time_lin` |
| `FLUIDNETWORK.INP_CURVE_READ` | INP text or byte range, curve ID text | `inp_curve_read` |

Counts/indices are dimensionless integers: `WORK_LEN` accepts counts/results through 9007199254740991;
packed counts through 1048576, subject to allocation/solver limits. `gga_solve` needs a C callback and is not registered.

The added functions give the answer of the C function of the same name. `INP_TIMES_READ` returns duration, hydraulic step and pattern step (s); `INP_PATTERN_READ` returns the multipliers; `INP_PUMP_READ` and `INP_VALVE_READ` return the found flag (0 or 1), then each text field as a byte offset and a length in the INP text, then the numbers of the record. A table range has the four counts (junctions, reservoirs, tanks, pipes), then the rows of each table in the order of the `INP_READ` result: for `INP_WRITE` each table first has an ID offset and ID length for each row (offsets are in the ID text), and the range ends with the units code and the headloss code. `INP_CONVERT_SI` uses the same layout without the IDs and returns the same layout in SI. Controls use the flat encoding of [x30](expansion/x30-pumps-and-valves-in-the-solv.md); each function returns the changed flag, then the link states. Not in the XLL: `gga_solve` (it needs a C callback), `sparse_pcg_solve` (it needs index arrays and work buffers that a worksheet range cannot hold), and `error_kind`, `error_kind_name` and `version` (library information, not a calculation). The `_U` twins serve `bulk_decay`, `pipe_travel_time`, `pipe_step_outlet_lag`, `wall_rate_first_order` and `tank_cmix_step`.

Losses return [head (m), derivative (s/m^2)]; demands return [flow (m^3/s), derivative (m^2/s)].
Pump curves return [h0 (m), r (m/(m^3/s)^c), c]; gain returns [head (m), derivative (s/m^2)],
flow at head returns [flow (m^3/s), derivative (m^2/s)]. Colebrook returns [factor, Reynolds derivative].
Resistance uses m/(m^3/s)^(1/0.54); tank outputs use m^2, m^3, m or s, as named.
Reynolds numbers, factors and exponents are dimensionless. `CHECK_SLICES` returns 0 on success.

Counted sequences start with a count. A network packs counted junctions [elevation m,demand m^3/s],
fixed heads [head m], then pipes [start,end,length m,diameter m,roughness,minor_loss,open].
Nodes start at zero: junctions, then fixed heads. `open` is 0/1; minor_loss is dimensionless.
Roughness is C (dimensionless), absolute roughness (m), or Manning n (s/m^(1/3)).
Law [code,viscosity m^2/s] codes: 0 Hazen-Williams, 1 Darcy-Weisbach, 2 Manning; input headloss codes match.

Flow-unit codes: 0 CFS, 1 GPM, 2 MGD, 3 IMGD, 4 AFD, 5 LPS, 6 LPM, 7 MLD, 8 CMH, 9 CMD.
`FLOW_UNIT_FACTOR` gives (m^3/s) per unit. `INP_COUNTS` returns [junctions,reservoirs,tanks,pipes].
`INP_READ` retains file units. Its row packs each table's ID byte-offset/length pairs then numeric records
in junction/reservoir/tank/pipe order, followed by unit/headloss codes. Reservoir records contain head.

`LDLT_SOLVE` returns the overwritten matrix followed by the solution as a column; a needs n*n entries, n <= 1024.
`EPS_RUN` model: counted junctions/reservoirs/tanks/pipes, law, counted pattern, pattern_step s, hydraulic_step s, steps.
Work: counted scratch values, junction records, fixed-head records. Results: counted heads, counted flows, tank levels.
The output row concatenates heads/flows/levels in step order. Inputs are copied; cells are not overwritten.
`EPS_RUN_CURVE_EULER` and `EPS_RUN_CURVE_TRAP` read the model of `EPS_RUN` and then, for each tank, a count and that many level, volume pairs (a count of 0 gives a round tank). A curve that does not cover the tank limits gives `#NUM!`. The trapezoidal run needs `junctions + pipes` more work values.
Packed output is limited to 16384 values; input ranges to 1048576 cells.

## Errors

| Failure | Excel result |
|---|---|
| Invalid numeric input or no finite result (`invalid_input`, `no_value`), including malformed numeric ranges | `#NUM!` |
| Other C failures, including singular matrix, no convergence, parse failure, or allocation failure | `#VALUE!` |

## Example

Synthetic inputs: prefix calls with `=` in Excel and adjust local formula separators if needed.
Multi-value results spill across columns. The harness prints 12 significant digits (`%.12g`, no trailing zeroes):
demand, Darcy and minor-loss results, then an invalid negative emitter coefficient.

<!-- expected output of the XLL harness example -->
```text
FLUIDNETWORK.EMITTER_FLOW(0.2,0.5,9) = 0.6, 0.0333333333333
FLUIDNETWORK.REYNOLDS(0.01,0.1,0.000001) = 127323.954474
FLUIDNETWORK.MINOR_LOSS(0.01,0.1,2) = 0.165310165885, 33.062033177
FLUIDNETWORK.EMITTER_FLOW(-1,0.5,9) = #NUM!
```

## Uncertainty

Use this section only when you have a standard deviation for each input. Existing formulas do not change: the same name, the same arguments and the same result as before.

One cell holds one number, so the plain name cannot also return a standard deviation. Each function that has measured inputs has a twin with `_U` at the end, for example `FLUIDNETWORK.REYNOLDS_U`. Its arguments are the inputs in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.

The result is a row for each output with three cells: value, standard deviation (the unit of its input) and note. The value has the same bits as the plain result. The note cell is empty, or holds `near_limit: <input>` when the nominal value plus or minus 2 standard deviations leaves the range of that input; the result is complete. An output that is not available has `#N/A` in the first two cells and the reason in the note cell. A refused call (an input outside its range, or a standard deviation that is negative, infinite or not a number) gives `#NUM!` or `#VALUE!` as in [Errors](#errors).

| Plain formula | Formula with standard deviations |
|---|---|
| `=FLUIDNETWORK.REYNOLDS(0.1, 0.2, 0.000001)` | `=FLUIDNETWORK.REYNOLDS_U(0.1, 0.2, 0.000001, 0.002, 0.001, 0.00000001)` |
| `=FLUIDNETWORK.EMITTER_FLOW(0.2, 0.5, 9)` | `=FLUIDNETWORK.EMITTER_FLOW_U(0.2, 0.5, 9, 0.01, 0, 0.5)` |
| `=FLUIDNETWORK.BULK_DECAY(1, -0.5, 2)` | `=FLUIDNETWORK.BULK_DECAY_U(1, -0.5, 2, 0.05, 0.01, 0.1)` |
| `=FLUIDNETWORK.PUMP_GAIN({50,100,2}, 1, 0.1)` | `=FLUIDNETWORK.PUMP_GAIN_U(50, 100, 2, 1, 0.1, 0, 0, 0, 0.01, 0.005)` |

The XLL has 22 twins, one for each function that has an uncertainty form in the C header (the Office.js add-in has the first 15): `REYNOLDS_U`, `DARCY_FRICTION_FACTOR_U`, `DARCY_WEISBACH_LOSS_U`, `COLEBROOK_FRICTION_FACTOR_U`, `CHURCHILL_FRICTION_FACTOR_U`, `HAALAND_FRICTION_FACTOR_U`, `HAZEN_WILLIAMS_RESISTANCE_U`, `HAZEN_WILLIAMS_LOSS_U`, `HAZEN_WILLIAMS_LOSS_RHW_U`, `DARCY_WEISBACH_LOSS_CW_U`, `MANNING_LOSS_U`, `MINOR_LOSS_U`, `EMITTER_FLOW_U`, `PRESSURE_DEMAND_U`, `PUMP_CURVE_ONE_POINT_U`, `BULK_DECAY_U`, `PIPE_TRAVEL_TIME_U`, `PIPE_STEP_OUTLET_LAG_U`, `WALL_RATE_FIRST_ORDER_U`, `TANK_CMIX_STEP_U`, `PUMP_GAIN_U` and `PUMP_FLOW_AT_HEAD_U`. They call the `_propagate` functions of the [C library](c-api.md). A function that Excel does not have today has no twin.

## Technical notes

### Build

From the repository root, run the project gate:

```sh
nice -n 10 tools/gate.sh
```

Required: `x86_64-w64-mingw32-gcc`, Rust target `x86_64-pc-windows-gnu`, and Wine.
The gate builds the C static library offline/locked with two jobs, uses rustc's native link libraries,
and compiles `excel-xll/src/xll.c` with `-shared -static-libgcc` and the harness with `-static-libgcc`.
Outputs: `target/xll/ricemath_fluidnetwork.xll` and `target/xll/harness.exe`.
Missing optional tools print SKIPPED; XLL execution is verified only when its prerequisites are available.

### The declarations

`excel-xll/src/xll_abi.h` contains our own declarations from public Microsoft Excel C API reference facts,
recorded in [PROVENANCE.md](../PROVENANCE.md). They use the project's MIT OR Apache-2.0 licence.
No Microsoft SDK file is in the tree or fetched. Compile-time checks pin 64-bit pointers, 2-byte XCHAR,
the XLOPER12 type field at offset 24 and total size 32 bytes.

### Lint and tests

GCC flags: C11, `-O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow`,
`-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference`,
`-Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src`.
clang-tidy uses `excel-xll/.clang-tidy`, Windows headers and warnings as errors; cppcheck uses C11,
`--platform=win64 --enable=warning,style,performance,portability --error-exitcode=1`.
Exceptions: `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`; fixed lint baselines apply.

The Wine harness stubs Excel callbacks, loads the XLL, checks every registration and exercises exported UDFs.
It checks errors and malformed inputs, and replays generated f64 fixtures bit for bit against native C results;
f32 and the unregistered callback solver are explicitly skipped. Install it by hand in Excel.
Run the replay and document check from the repository root after building:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-network-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidnetwork.xll target/xll/fixture_results.tsv tests/fixtures
```

The prefix is `target/xll/wine`; DLL overrides disable `mscoree` and `mshtml`.
The included `docs.h` requires one table row per registered Excel ID and compares the example with exported UDF results.
A missing document/block or differing line fails the harness, which prints the first differing line.

The gate runs `tests/xll_coverage.rs`, which reads the C header and fails when a function with an uncertainty form has no twin. The harness compares them with `tests/data/uncertain_reference.tsv`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
