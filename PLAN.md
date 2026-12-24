# PLAN: ricemath-fluid-network

Status: all rows of release 0.1 are done. The owner decides on the release and then publishes.
Nothing is published yet; the crate keeps `publish = false`.

Plan row: FLUID-5 (`ricemathplan/domains/fluid-fluids-aero.md`): "Pipe network hydraulics (gradient method,
Todini-Pilati), EPANET .inp reader, extended period". Port source named by the plan: EPANET
(OpenWaterAnalytics/EPANET, MIT, audit 2026-11-21), WNTR (BSD), Todini and Pilati 1988. Size XL; the shelf
milestone S4 says "FLUID-5 decision". Risk R4-2: the EPANET licence and an existing Rust port (none found).

## Why the crate is still worth it (the plan row is XL and a "decision" item)

1. No Rust network solver exists (plan scan 2026-11-21); Python has WNTR and the EPANET bindings (C code).
2. `no_std`, `f32` and `f64`, no allocation (caller work slices), the same bits on every platform: for WASM
   calculators, embedded controllers of small systems and bindings.
3. Release 0.1 is cut to what two routes can check: closed-form head losses, pump curves, demands, the
   gradient solve and a fixed-step extended period, each against mpmath at 60 digits and a second route.
4. Clean provenance: written from the equations; no EPANET, WNTR or other solver code read or ported.
5. The parts (head losses with their derivatives, pump curves, emitters) are useful on their own.

## Scope of release 0.1 (decisions the owner can change)

SI units (m, m^3/s, s; heads in m of water). For `f32` and `f64`, `no_std`, no allocation, no unsafe code.

| Module | Functions | Row |
|---|---|---|
| `model` | types `Junction`, `FixedHead`, `Pipe`, `Tank`, `Network`, `Options`, `Stats`; `Network::check`, `Tank::check`, `Options::standard`, `Options::check`, `check_slices`, `work_len`, `GRAVITY` | seed |
| `linalg` | `ldlt_solve` (dense LDL^T, pivot test) | seed |
| `headloss` | `hazen_williams_resistance`, `hazen_williams_loss` | seed |
| `darcy` | `reynolds`, `darcy_friction_factor`, `darcy_weisbach_loss` | DARCY-WEISBACH |
| `manning`, `minor` | `manning_loss`; `minor_loss` | MANNING-AND-MINOR-LOSS |
| `pump` | `pump_curve_one_point`, `pump_curve_three_points`, `pump_gain` | PUMP-CURVES |
| `demand` | `emitter_flow`, `pressure_demand` | EMITTERS-AND-PRESSURE-DEMAND |
| `tank` | `tank_area`, `tank_volume`, `tank_step`, `pattern_factor` | TANKS-AND-PATTERNS |
| `gga` | `gga_solve` | GGA-SOLVE |
| `inp` | `inp_counts`, `inp_read`, `flow_unit_factor` (types `FlowUnits`, `HeadlossFormula`, `InpCounts`, `InpOptions`, `InpTables`) | INP-READER |
| `law` | `pipe_loss` (type `Law`) | PIPE-LAW |
| `eps` | `eps_run` (types `EpsModel`, `EpsBuffers`, `EpsResults`) | EXTENDED-PERIOD |

Scope cuts (all later work): pumps and valves inside the solve (status logic: check valves, PRV, PSV, FCV,
TCV, pump shutoff), emitters and pressure-driven demand inside the solve, controls and rules, water quality,
tank events inside a time step (intermediate steps when a tank fills or empties), variable-area tanks
(volume curves), the input sections other than the six of `src/inp.rs` (patterns, curves, pumps, valves,
controls, times), unit conversion of a whole input file, a writer of input files, sparse storage (the dense
solver is O(n^3): small and medium networks only), the rounded Hazen-Williams form, Colebrook-White.

## Design points

- G1. Float: the sealed trait `Float` (`src/float.rs`) for `f32` and `f64`. `sqrt`, `powf`, `ln`, `ln_1p`,
  `log10`, `exp`, `floor` go through `libm`, so results are the same bits on every platform.
- G2. `no_std` without the default feature `std`. No allocation: the solvers take `work` (at least
  `work_len(junctions, pipes) = nj (nj + 1) + 2 np` values) and result slices. `#![forbid(unsafe_code)]`.
  Only dependency: `libm`.
- G3. Errors: `Error::InvalidInput { name, reason }` (the first bad argument in the order of the signature;
  a model gives the slice name `junctions`, `fixed`, `pipes`, `tanks`, `pattern`, `work`, `heads`,
  `flows`), `Error::Singular { junction }` (a junction without a path through open pipes to a fixed head),
  `Error::NoConvergence { iterations }`, `Error::NoValue` (a result not finite in the type) and
  `Error::Parse { line, reason }` (the input file reader).
- G4. Head loss laws in SI units. Hazen-Williams is the velocity form `V = 0.849 C R^0.63 S^0.54` with the
  exact exponents (`n = 1/0.54`); the rounded `10.67 / 1.852 / 4.87` form differs by about 0.1 percent
  (decision for the owner: offer it as a later option). Darcy-Weisbach: laminar `64/Re` up to Re 2000
  (Hagen-Poiseuille, also at q = 0), Swamee-Jain from Re 4000, and a cubic Hermite in Re between (value
  and slope match at both knots: a rule of this crate). Every law returns `[h, dh/dq]` with `h` of the
  sign of `q`; the solver needs the derivative.
- G5. Network: junctions `0 .. nj`, fixed-head nodes after them; a pipe from `start` to `end`, positive flow
  from start to end; a closed pipe carries 0. The solver takes the loss law as a closure
  `FnMut(pipe index, q) -> [h, dh/dq]`, so `gga` does not depend on the law modules.
- G6. Solver: the global gradient method (Newton on the loop head losses with exact continuity by a linear
  solve of the junction heads each iteration), dense LDL^T (`linalg`, from the ricemath-frame seed, same
  author) with the pivot test `D[j] > 1024 eps A[j][j]`. Start flows: 1 m/s in each open pipe. The slope
  of a pipe is raised to `sqrt(eps) * max slope` (a small flow has a slope near 0); this changes the path
  of the iteration, not its fixed point. Stop when the relative flow change is not more than the tolerance
  in two iterations in a row (`Options::standard`: `sqrt(eps)`, 100 iterations).
- G7. Extended period: fixed hydraulic steps, demands times the pattern factor of the step start time,
  tanks as fixed heads (elevation + level), then one explicit step of each tank level clamped to its
  limits. A full tank keeps its level; its pipes stay open (later: link status).
- G8. Pump curves `h = h0 - r q^c`: the one-point rule (shutoff 4/3 of the design head, zero head at twice
  the design flow, `c = 2`) is a rule of this crate; the three-point exponent uses `ln_1p` of the small
  ratios (the plain `ln(q2/q1)` loses digits when the flows are near; a fixture row rejects it). The speed
  enters by the affinity laws `h(q, s) = s^2 h(q/s, 1)`.
- G9. The input file reader keeps the values and units of the file (no conversion); `flow_unit_factor`
  gives m^3/s per unit from exact definitions. IDs are `&str` slices of the caller text. The format subset
  is defined by the module doc of `src/inp.rs` and by the second parser of the generator.

## Fixture layout

Each fixture row has the columns `function`, `args`, `error`, `o`, `scale`, `k`, `x`, `mono`, `group`.
`args` is a comma-separated list of the arguments as exact values of the type. The first argument of a
function with a vector result (`[T; 2]`, `[T; 3]`) is the entry; the row value is that entry.

| Function | args |
|---|---|
| `hazen_williams_loss` | entry, q, length, diameter, c |
| `hazen_williams_resistance` | length, diameter, c |
| `reynolds`; `darcy_friction_factor` | q, diameter, viscosity; re, rel_roughness |
| `darcy_weisbach_loss` | entry, q, length, diameter, roughness, viscosity |
| `manning_loss`; `minor_loss` | entry, q, length, diameter, n; entry, q, diameter, k |
| `pump_curve_one_point`; `pump_curve_three_points` | entry, flow, head; entry, q0, h0, q1, h1, q2, h2 |
| `pump_gain` | entry, h0, r, c, speed, q |
| `emitter_flow`; `pressure_demand` | entry, coefficient, exponent, pressure; entry, required, p_min, p_required, pressure, exponent |
| `tank_area`; `tank_volume`; `tank_step` | tank (elevation, init, min, max, diameter); tank, level; tank, level, inflow, dt |
| `pattern_factor` | n, factors (n), step, time |
| `pipe_loss` | entry, law (0 Hazen-Williams, 1 Darcy-Weisbach, 2 Manning), viscosity, q, length, diameter, roughness, minor_loss |
| `gga_solve` | kind (0 head, 1 flow), entry, nj, nf, np, junctions (elevation, demand), fixed (head), pipes (start, end, length, diameter, C, minor, open 0/1); Hazen-Williams plus minor loss |
| `eps_run` | kind (0 head, 1 flow, 2 level), entry (`step * count + item`), nj, nr, nt, np, steps, hydraulic step, pattern step, npat, junctions, reservoirs (head), tanks (5), pipes (7), pattern |
| `inp_counts`; `inp_read` | file (1 to 8, `tests/common/mod.rs`), entry (0 junctions, 1 reservoirs, 2 tanks, 3 pipes); file, kind, entry |
| `flow_unit_factor` | code (0 CFS, 1 GPM, 2 MGD, 3 IMGD, 4 AFD, 5 LPS, 6 LPM, 7 MLD, 8 CMH, 9 CMD) |

`inp_read` kinds: 0 junction elevation, 1 junction demand, 2 reservoir head, 3 to 7 tank elevation, init,
min, max, diameter, 8 and 9 pipe start and end node numbers, 10 length, 11 diameter, 12 roughness, 13 minor
loss, 14 open (1/0), 15 units code, 16 headloss code (0 H-W, 1 D-W, 2 C-M); the entry counts the items of
one kind in file order. The decoders are in `tests/common/mod.rs` (`int`, `at`, `tank`, `loss_pipe`,
`network`, `eps`, `inp_text`).

## Sources and validation routes

- Route O: mpmath at 60 digits of the closed forms (`tools/oracle/formulas.py`); for the networks the
  gradient method at 60 digits iterated to a relative change of 1e-50; the input files are written by the
  generator from the values of route O.
- Route S (independent, 100 digits): other forms of each law (logs, the velocity forms, `mpmath.quad` of
  the tank area), derivatives by `mpmath.diff`, the cubic transition from a 4 x 4 linear system, the
  three-point exponent by `mpmath.findroot`, the networks in the node-head formulation by
  `mpmath.findroot`, the input files by a second parser. The generator stops when O and S differ by more
  than `1e-40` of the scale.
- Route X: independent float64 values: the `fluids` package (Reynolds number, laminar and Swamee-Jain
  friction factors, Manning velocity, `head_from_K`), `scipy.optimize.root` for the networks without minor
  losses, numpy for the other closed forms; kept within `1e-9` of the scale. These packages were called
  for values; their source was not read. No package reads input files or runs an extended period offline
  (WNTR and EPANET are not installed): those rows have no x value.
- Route P: the column `mono` and the property tests of each test file (odd symmetry, continuity at the
  knots, continuity at each junction, mass balance of the tanks, round trip of the input files).
- The bound of each row: `|y - o| <= k (eps scale + tiny)`. `scale` is `|o|`, the sum of `|terms|` of the
  defining form (pump gain, the friction factor in the transition), or the largest `|value|` of the same
  output class (heads, flows, levels) of one network. `k` is the smallest power of two at least 4 times
  the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`) over the rows of one
  call, and at least 16 (the network with high heads and small losses needs 4096 to 16384: its flows come
  from head differences 2000 times smaller than the heads).
- Hard cases with rows: a 50 nm "pipe" (a numeric test of the form: the plain `r |q|^n` overflows `r` in
  `f32`, 3 rows reject it); flows from 1e-19 to 40 m^3/s and both signs; the friction factor at Re 1999,
  2000, 2001, 3999, 4000, 4001 and inside the transition; Re to 1e8; a three-point pump curve with flows
  1e-4 apart (the plain exponent is rejected in both types); the pump slope at q = 0 for c < 1 (NoValue);
  pressures at and near both demand limits; the tank clamp at both limits; long pattern times (1e6 s); a
  network with heads of 1000 m and losses of 0.5 m; a closed pipe; a pipe between two fixed heads; an
  inflow junction; a junction island (Singular); a tank that reaches its top level; six input files with
  one planted error each (unknown node, bad number, CV status, data before a section, too few fields,
  unknown units).
- f32 rule: an argument not finite in f32 is `InvalidInput`; a result not finite in f32 is `NoValue`.

## Accuracy table

Errors are the largest route O `worst` values from [the validation report](docs/validation-report.json),
in units of each fixture row's `eps * scale + tiny` (not relative errors or percentages).
`eps` is the type's machine epsilon, `scale` is the row scale and `tiny` is its smallest normal
positive value. These are measured fixture results, not bounds for arbitrary inputs.

| Function | f64 error | f32 error |
|---|---:|---:|
| `hazen_williams_resistance` | 3.610e1 | 6.008e0 |
| `hazen_williams_loss` | 2.781e1 | 7.305e0 |
| `reynolds` | 9.651e-1 | 9.168e-1 |
| `darcy_friction_factor` | 1.852e0 | 1.723e0 |
| `darcy_weisbach_loss` | 1.508e0 | 1.655e0 |
| `manning_loss` | 3.484e0 | 3.277e0 |
| `minor_loss` | 1.846e0 | 1.763e0 |
| `pump_curve_one_point` | 9.600e-1 | 5.798e-1 |
| `pump_curve_three_points` | 1.081e1 | 1.230e1 |
| `pump_gain` | 1.166e0 | 1.108e0 |
| `emitter_flow` | 9.273e-1 | 6.941e-1 |
| `pressure_demand` | 1.172e0 | 8.906e-1 |
| `tank_area` | 0.000e0 | 3.200e-1 |
| `tank_volume` | 0.000e0 | 3.200e-1 |
| `tank_step` | 1.667e-1 | 4.501e-1 |
| `pattern_factor` | 0.000e0 | 0.000e0 |
| `gga_solve` | 2.279e3 | 7.155e2 |
| `inp_counts` | 0.000e0 | 0.000e0 |
| `inp_read` | 0.000e0 | 0.000e0 |
| `flow_unit_factor` | 7.133e-1 | 0.000e0 |
| `pipe_loss` | 1.176e1 | 3.546e0 |
| `eps_run` | 9.646e0 | 1.159e1 |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions come from a float mirror of the stated method in the generator, not from the code of the row. If
a row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in
the commit message: the function, the fixture rows (arguments), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

Key prefix `FNET-`.

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `headloss`, `model`, `linalg`, oracle, fixtures, stubs, specs, gate | - |
| DARCY-WEISBACH | `darcy` | - |
| MANNING-AND-MINOR-LOSS | `manning`, `minor` | - |
| PUMP-CURVES | `pump` | - |
| EMITTERS-AND-PRESSURE-DEMAND | `demand` | - |
| TANKS-AND-PATTERNS | `tank` | - |
| GGA-SOLVE | `gga` | - |
| INP-READER | `inp` | - |
| PIPE-LAW | `law` | DARCY-WEISBACH, MANNING-AND-MINOR-LOSS |
| EXTENDED-PERIOD | `eps` | TANKS-AND-PATTERNS, GGA-SOLVE, PIPE-LAW |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | The C library `capi/`, its header, tests and `docs/c-api.md` with a gated example | release row |
| PYTHON-1 to -4 | Python ctypes package, fixture replay, threads and `docs/python.md` with a checked example | C library rows |
| WASM-1 to -4 | WebAssembly module, JavaScript wrapper, types, fixture replay and `docs/wasm.md` with a gated Node example | C library rows |

Each function row edits only its own module file(s) and spec file(s) and makes its own test file, so the
seven rows without a dependency run in parallel on disjoint files. Only the seed and the report row edit
`src/lib.rs` and `tools/gate.sh`; only the seed and the release row edit `Cargo.toml`, `README.md`,
`CHANGELOG.md` and `PLAN.md`.

## Later, not in 0.1

The scope cuts above; a Python package, calculator pages, a C ABI and other languages; the platform matrix;
WNTR or EPANET as a route X (needs an install and the owner's approval); network files of real utilities
(data licences not checked).

## Not measured or not done in the seed

- No book or paper was read: every citation is `read: none` with locator `missing`. The input format subset
  is written from memory and defined by the module doc; it was not compared with the EPANET manual.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float mirror
  uses numpy's `power`, `log10`, `log1p`; the crate uses `libm`; the factor 4 covers the difference.
- `linalg::ldlt_solve` is public and has unit tests but no fixture rows of its own; the solver rows test it
  through `gga_solve` and `eps_run`.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- CI: `.github/workflows/ci.yml` runs `tools/gate.sh` on Linux only; the wider platform matrix is not run. Speed is measured in `docs/benchmarks.md`.
