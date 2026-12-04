# Excel XLL

## Status

The XLL is implemented for **64-bit Excel for Windows only**. It is not published.
It is never code-signed (owner decision D55). This checkout builds an unsigned add-in;
there is no signing step or certificate placeholder.

## Which route

The [Office.js add-in](excel.md) serves Excel on the web, Mac and Windows where
Office.js custom functions and its shared runtime are available. The XLL serves
Windows desktop Excel without a web server. Its native calls avoid the JavaScript
and WebAssembly bridge and can be faster on large sheets; no speed benchmark is claimed.
Both use the same `FLUIDNETWORK.<ID>` names, so load only one route at a time.
The XLL calls the [C library](c-api.md) and calculates in double precision (`f64`).
It computes hydraulic quantities; it does not assess network adequacy.

## Functions

Arguments appear in worksheet order. All numeric inputs must be finite. Lengths and
pressure heads use m, flow uses m^3/s, and time uses s unless stated otherwise.
Pressure is a head, not Pa. Ranges are copied row by row. Leave adjacent cells empty
for array results; Excel versions without dynamic arrays need array entry.
The C function column omits its common `rm_fluidnetwork_` prefix.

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

Counts and indices are dimensionless integers. `WORK_LEN` accepts counts up to
9007199254740991 and rejects results above that value. Packed counts are at most
1048576; actual array, allocation and solver limits can be smaller. No worksheet
form of `gga_solve` is registered: it requires a C loss callback. `EPS_RUN` supplies
the selected pipe law internally.

Loss functions return a row [head loss (m), flow derivative (s/m^2)]. Demand functions
return [flow (m^3/s), pressure derivative (m^2/s)]. Pump curves return
[h0 (m), r (m/(m^3/s)^c), c (dimensionless)]. Pump gain returns [head (m), derivative
(s/m^2)]; pump flow at head returns [flow (m^3/s), derivative (m^2/s)]. Colebrook
returns [friction factor, Reynolds derivative], both dimensionless. Resistance uses
m/(m^3/s)^(1/0.54). Tank functions return area (m^2), volume (m^3), level (m) or
fill time (s), as named. Reynolds number, friction factors and pattern factors are
dimensionless. `CHECK_SLICES` returns numeric 0 on success. `INP_COUNTS` returns a
row [junctions,reservoirs,tanks,pipes].

A counted record sequence starts with its record count. A network packs counted
junctions [elevation m,demand m^3/s], counted fixed heads [head m], then counted pipes
[start,end,length m,diameter m,roughness,minor_loss,open]. Node indices start at zero,
junctions first, fixed heads next. `open` is 0 or 1; minor_loss is dimensionless.
Roughness is C (dimensionless), absolute roughness (m), or Manning n (s/m^(1/3)).
A law is [code,viscosity m^2/s]: 0 Hazen-Williams, 1 Darcy-Weisbach, 2 Manning.
The input headloss codes are also 0 H-W, 1 D-W, 2 C-M.

Flow unit codes are 0 CFS, 1 GPM, 2 MGD, 3 IMGD, 4 AFD, 5 LPS, 6 LPM, 7 MLD,
8 CMH, 9 CMD. `FLOW_UNIT_FACTOR` gives (m^3/s) per input unit. `INP_READ` retains
file values and units; it does not convert the network to SI. Its row contains,
for each table in junction/reservoir/tank/pipe order, all ID byte-offset/length
pairs followed by the numeric records, then the flow-unit and headloss codes.
Reservoir records contain head; tank records use the five fields above.

`LDLT_SOLVE` returns a column of the overwritten matrix followed by the solution.
The matrix has at least n*n entries for an n-entry right-hand side; n is at most
1024. `EPS_RUN` packs counted junctions, reservoirs, tanks and pipes, then law,
counted pattern factors, pattern_step s, hydraulic_step s and integer steps.
Its work buffers contain counted scratch values, counted junction records and
counted fixed-head records. Result buffers contain counted heads, counted flows,
then remaining tank levels. The returned row concatenates heads, flows and levels,
each in step order. Range inputs are copied; worksheet cells are not overwritten.
The adapter limits packed output to 16384 values and range inputs to 1048576 cells.

## Errors

| Failure | Excel result |
|---|---|
| Invalid numeric input or no finite result (`invalid_input`, `no_value`), including malformed numeric ranges | `#NUM!` |
| Other C failures, including singular matrix, no convergence, parse failure, or allocation failure | `#VALUE!` |

The XLL returns Excel error cells. It does not expose the C error detail structure
in the worksheet. A bad scalar conversion can also be rejected by Excel itself.

## Build

From the repository root, run the project gate:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require `x86_64-w64-mingw32-gcc`, the installed Rust target
`x86_64-pc-windows-gnu`, and Wine for execution. They build the C static library:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-fluid-network-capi
nice -n 10 cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-fluid-network-capi --crate-type staticlib -- --print native-static-libs
```

The gate uses the native link libraries printed by rustc, then invokes the MinGW
compiler on `excel-xll/src/xll.c` with `-shared -static-libgcc` and on
`excel-xll/tests/harness.c` with `-static-libgcc`. The output add-in is
`target/xll/ricemath_fluidnetwork.xll`; the test executable is `target/xll/harness.exe`.
The static library is under `target/x86_64-pc-windows-gnu/release/`.
The gate prints SKIPPED for unavailable optional tools. A green run proves XLL
execution only when the cross compiler, target and Wine steps actually run.

## Install and unblock

These are **owner steps**, performed in Windows desktop Excel after reviewing the
build. The XLL is never signed (D55); there is no certificate to install.

1. Copy `ricemath_fluidnetwork.xll` to a trusted local folder that you control.
2. For a downloaded file, right-click the copied XLL in File Explorer, select
   **Properties**, tick **Unblock**, then select **Apply** and **OK**. If Unblock
   is absent, the file may have no download mark.
3. In 64-bit Excel, open **File > Options > Add-ins**. Select **Excel Add-ins** in
   the Manage list, select **Go**, then **Browse** and choose the unblocked XLL.
   Tick its entry and select **OK**.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Follow your
   organization's policy; obtain owner approval where required. Unblock does not
   make the binary signed or override administrator policy.
5. Load only one FLUIDNETWORK add-in route, then enter a formula from the example.

## The declarations

`excel-xll/src/xll_abi.h` contains our own interoperability declarations, written
from facts in the public Microsoft Excel C API reference, as recorded in
[PROVENANCE.md](../PROVENANCE.md). No Microsoft SDK file is in the tree or fetched
by the build. These declarations are project text under the repository's MIT OR
Apache-2.0 licence; they are not a redistributed Microsoft SDK.
Compile-time size checks pin 64-bit pointers, 2-byte XCHAR, the XLOPER12 type field
at offset 24, and total XLOPER12 size 32 bytes. This pins the supported layout;
it does not claim a 32-bit ABI or a live Excel integration test.

## Lint and tests

The gate uses C11, `-O2`, `-Wall -Wextra -Wpedantic -Werror`,
`-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes`,
`-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference`,
`-Wdouble-promotion -Wvla -fanalyzer`, with `-Icapi/include -Iexcel-xll/src`.
It runs clang-tidy with `excel-xll/.clang-tidy`, Windows target headers and warnings
as errors, and cppcheck with `--platform=win64`, C11, warning/style/performance/
portability checks and `--error-exitcode=1`. Exception syntax is
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`;
exceptions must also meet the fixed lint baseline.

The harness exports the Excel callback stub, loads the real XLL, checks every
registration and exercises exported UDFs. It replays generated f64 fixture results
against the native C results bit for bit; f32 cases and the unregistered callback
solver are skipped explicitly. It checks error mappings and malformed arguments.
This tests the DLL boundary under Wine; installing in actual Excel remains an
owner step.

Run the same replay and document check from the repository root:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-network-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidnetwork.xll target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix is `target/xll/wine`. The DLL overrides disable `mscoree` and
`mshtml`. The harness's `docs.c` check requires one function-table row per registered
Excel ID and compares the following text block with results of exported UDF calls.
It prints the first differing line and fails if the document or example is absent.

## Example

These are synthetic inputs, not network design recommendations. Prefix each
function call with `=` in Excel; local formula separators can differ. Multi-value
results spill across columns. The harness prints numeric results with 12 significant
digits (`%.12g`), omitting trailing zeroes. The examples cover demand, Darcy and
minor-loss modules, followed by an invalid negative emitter coefficient.

<!-- expected output of the XLL harness example -->
```text
FLUIDNETWORK.EMITTER_FLOW(0.2,0.5,9) = 0.6, 0.0333333333333
FLUIDNETWORK.REYNOLDS(0.01,0.1,0.000001) = 127323.954474
FLUIDNETWORK.MINOR_LOSS(0.01,0.1,2) = 0.165310165885, 33.062033177
FLUIDNETWORK.EMITTER_FLOW(-1,0.5,9) = #NUM!
```
