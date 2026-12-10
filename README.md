# ricemath-fluid-network

This crate calculates the hydraulics of water pipe networks in Rust.
It gives head loss and head in m of water, flow in m^3/s and tank level in m.
It is for engineers and developers who model water distribution systems.
It uses the Hazen-Williams, Darcy-Weisbach and Chezy-Manning head loss methods and the Todini-Pilati global gradient method.

- `no_std` support (the default feature is `std`).
- No allocation: all work and result buffers are caller-owned slices.
- No unsafe code.
- `f32` and `f64` for every function.
- One dependency: `libm`. Transcendental math goes through `libm` via the sealed `Float` trait.
- Declared minimum Rust version `1.85`. This is not a claim of a tested build on that toolchain.

## Install

```sh
cargo add ricemath-fluid-network
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-fluid-network = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

For JavaScript, install the npm package. Use Node 22 or later.

```sh
npm install @ricemath/fluid-network
```

See [docs/wasm.md](docs/wasm.md).

## Example

This example calculates Hazen-Williams head loss and its derivative. The inputs are synthetic test values.
Head loss follows the sign of flow. The derivative is even in flow.

```rust
use ricemath_fluid_network::{Error, hazen_williams_loss};

fn main() -> Result<(), Error> {
    // Test inputs: flow in m^3/s, length and inner diameter in m; C is dimensionless.
    let [head_loss, slope] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0)?;
    let [reverse_loss, reverse_slope] = hazen_williams_loss(-0.1_f64, 1000.0, 0.3, 130.0)?;
    assert!(head_loss > 0.0); // m of water
    assert!(slope > 0.0); // m / (m^3/s)
    assert_eq!(reverse_loss.to_bits(), (-head_loss).to_bits());
    assert_eq!(reverse_slope.to_bits(), slope.to_bits());
    Ok(())
}
```

The same example runs in [tests/doc_examples.rs](tests/doc_examples.rs).
Change the flow suffix to `_f32` for single precision.
Lengths and diameters are in m. Kinematic viscosity is in m^2/s.
Pressure arguments are pressure heads in m, not pressures in Pa.

## What you can calculate

The [guide index](docs/guide/index.md) finds a function by quantity and method.
Each function is available at the crate root. The links in the table open the source documentation.
Run `cargo doc --offline --locked --no-deps --open` for signatures, domains and errors.
For head loss functions, `[h, dh/dq]` has units `[m, m/(m^3/s)]`.

| Function | Compute / method | Inputs and output units |
|---|---|---|
| [`hazen_williams_resistance`](src/headloss.rs) | Hazen-Williams resistance, SI velocity form | Length/diameter m, C dimensionless; r in m/(m^3/s)^n, n = 1/0.54 |
| [`hazen_williams_loss`](src/headloss.rs) | Signed Hazen-Williams loss and slope | Flow m^3/s, length/diameter m, C dimensionless; [h, dh/dq] |
| [`reynolds`](src/darcy.rs) | Reynolds number from pipe flow | Flow m^3/s, diameter m, viscosity m^2/s; dimensionless Re |
| [`darcy_friction_factor`](src/darcy.rs) | Darcy friction factor: laminar, Hermite transition, Swamee-Jain | Re and relative roughness dimensionless; dimensionless factor |
| [`darcy_weisbach_loss`](src/darcy.rs) | Darcy-Weisbach loss and slope | Flow m^3/s, length/diameter/absolute roughness m, viscosity m^2/s; [h, dh/dq] |
| [`manning_loss`](src/manning.rs) | Chezy-Manning full circular pipe loss | Flow m^3/s, length/diameter m, n in s/m^(1/3); [h, dh/dq] |
| [`minor_loss`](src/minor.rs) | Fitting loss from coefficient K | Flow m^3/s, diameter m, K dimensionless; [h, dh/dq] |
| [`pump_curve_one_point`](src/pump.rs) | Quadratic pump curve from one operating point | Flow m^3/s, head m; [h0 in m, r in m/(m^3/s)^c, c dimensionless] |
| [`pump_curve_three_points`](src/pump.rs) | Power-law pump curve from shutoff and two operating points | Points [m^3/s, m]; [h0 in m, r in m/(m^3/s)^c, c dimensionless] |
| [`pump_gain`](src/pump.rs) | Pump gain and slope using speed affinity laws | Curve as above, relative speed dimensionless, flow m^3/s; [m, m/(m^3/s)] |
| [`emitter_flow`](src/demand.rs) | Power-law emitter flow and pressure derivative | Head m, coefficient (m^3/s)/m^exponent, exponent dimensionless; [m^3/s, (m^3/s)/m] |
| [`pressure_demand`](src/demand.rs) | Wagner-Shamir-Marks pressure-driven demand | Demand m^3/s, heads m, exponent dimensionless; [m^3/s, (m^3/s)/m] |
| [`tank_area`](src/tank.rs) | Cylindrical tank cross-section | Tank dimensions m; area m^2 |
| [`tank_volume`](src/tank.rs) | Cylindrical tank water volume | Tank dimensions and level m; volume m^3 |
| [`tank_step`](src/tank.rs) | Explicit mass balance with level clamp | Level m, net inflow m^3/s, duration s; level m |
| [`pattern_factor`](src/tank.rs) | Repeating piecewise constant demand multiplier | Factors dimensionless, step/time s; dimensionless factor |
| [`pipe_loss`](src/law.rs) | Select head loss law and add minor loss | Pipe data in selected law's units, flow m^3/s; [h, dh/dq] |
| [`gga_solve`](src/gga.rs) | Todini-Pilati global gradient steady-state solve | SI network and loss closure; heads m, flows m^3/s, dimensionless convergence change |
| [`eps_run`](src/eps.rs) | Fixed-step extended-period hydraulic simulation | SI model, time steps s; heads/levels m, flows m^3/s |
| [`inp_counts`](src/inp.rs) | Count supported EPANET .inp records | Text; dimensionless record counts |
| [`inp_read`](src/inp.rs) | Read supported EPANET .inp records into slices | Text; values retain file units, options identify flow units and loss law |
| [`flow_unit_factor`](src/inp.rs) | Convert a flow unit to SI | FlowUnits enum; factor in (m^3/s) per file flow unit |
| [`work_len`](src/model.rs) | Size steady-state solver workspace | Junction/pipe counts; dimensionless count of float slots |
| [`check_slices`](src/model.rs) | Validate workspace and result lengths | Network and slices; unitless length checks |

Root types include `Junction`, `FixedHead`, `Pipe`, `Tank`, `Network`, `Options`, `Stats`,
`Law`, `EpsModel`, `EpsBuffers`, `EpsResults`, `FlowUnits`, `HeadlossFormula`, `InpCounts`,
`InpOptions`, `InpTables`, `Float` and `Error`. `GRAVITY` is in m/s^2.
`Network::check`, `Tank::check` and `Options::check` validate inputs.
`Network::nodes` counts nodes. `Options::standard` gives the solver defaults.
The module-only [`linalg::ldlt_solve`](src/linalg.rs) solves a dense symmetric positive
definite system in place. Its units follow the matrix and right-hand side of the caller.

## Functions

The table shows the 22 release functions. The API documentation also describes the shared model checks, work sizing and the linear solver.
The summaries and domains are short forms of `spec/*.yaml`. All numeric arguments must be finite.
L is length and d is diameter.

The error columns give the largest route O `worst` values from [the validation report](docs/validation-report.json).
The unit is `eps * scale + tiny` of each fixture row. The values are not relative errors or percentages.
`eps` is the machine epsilon of the type. `scale` is the row scale. `tiny` is the smallest normal positive value of the type.
These are measured fixture results, not bounds for arbitrary inputs.

| Function | What it gives | Domain (short form) | Method | f64 error | f32 error |
|---|---|---|---|---:|---:|
| `hazen_williams_resistance` | Hazen-Williams pipe resistance | L, d, C > 0 | SI velocity form | 3.610e1 | 6.008e0 |
| `hazen_williams_loss` | Hazen-Williams head loss and dh/dq | q finite; L, d, C > 0 | SI velocity form | 2.781e1 | 7.305e0 |
| `reynolds` | Full-pipe Reynolds number | q finite; d, viscosity > 0 | Velocity times diameter / viscosity | 9.651e-1 | 9.168e-1 |
| `darcy_friction_factor` | Darcy friction factor | Re > 0; relative roughness >= 0 | 64/Re, Hermite, Swamee-Jain | 1.852e0 | 1.723e0 |
| `darcy_weisbach_loss` | Darcy-Weisbach head loss and dh/dq | q finite; L, d, viscosity > 0; roughness >= 0 | Laminar form or friction factor | 1.508e0 | 1.655e0 |
| `manning_loss` | Chezy-Manning head loss and dh/dq | q finite; L, d, n > 0 | Full-pipe velocity form | 3.484e0 | 3.277e0 |
| `minor_loss` | Fitting head loss and dh/dq | q finite; d > 0; K >= 0 | K v abs(v) / (2g) | 1.846e0 | 1.763e0 |
| `pump_curve_one_point` | Pump curve [h0, r, c] from one point | flow, head > 0 | Quadratic through three derived points | 9.600e-1 | 5.798e-1 |
| `pump_curve_three_points` | Pump curve [h0, r, c] from three points | 0 < q1 < q2; h0 > h1 > h2 >= 0; q0 = 0 | Exponent from ln_1p ratios | 1.081e1 | 1.230e1 |
| `pump_gain` | Pump head gain and dh/dq at relative speed | h0, c, speed > 0; r, q >= 0 | Affinity laws | 1.166e0 | 1.108e0 |
| `emitter_flow` | Emitter flow and pressure derivative | coefficient >= 0; exponent > 0; pressure finite | Clamped power law | 9.273e-1 | 6.941e-1 |
| `pressure_demand` | Junction demand and pressure derivative | required >= 0; exponent > 0; p_required > p_min | Power law between pressure bounds | 1.172e0 | 8.906e-1 |
| `tank_area` | Cylindrical tank area | valid Tank | Circular area | 0.000e0 | 3.200e-1 |
| `tank_volume` | Cylindrical tank volume | valid Tank; level within bounds | Area times level | 0.000e0 | 3.200e-1 |
| `tank_step` | Tank level after one explicit step | valid Tank; level within bounds; inflow finite; dt > 0 | Explicit mass balance, clamped | 1.667e-1 | 4.501e-1 |
| `pattern_factor` | Repeating demand-pattern multiplier | nonempty factors >= 0; step > 0; time >= 0 | Floor and periodic index | 0.000e0 | 0.000e0 |
| `gga_solve` | Junction heads and pipe flows | valid Network and caller slices | Global gradient, dense LDL^T | 2.279e3 | 7.155e2 |
| `inp_counts` | Core input-section record counts | UTF-8 text; supported subset | Line and section scan | 0.000e0 | 0.000e0 |
| `inp_read` | Core input records and options in caller slices | UTF-8 text; slices sized by inp_counts | Two passes; nodes before pipes | 0.000e0 | 0.000e0 |
| `flow_unit_factor` | m^3/s per input flow unit | FlowUnits enum (ten units) | Exact unit definitions | 7.133e-1 | 0.000e0 |
| `pipe_loss` | Pipe head loss plus minor loss and dh/dq | L, d, roughness > 0; minor >= 0; q finite | Selected loss law plus minor loss | 1.176e1 | 3.546e0 |
| `eps_run` | Heads, flows and tank levels over time | valid model; pattern; positive steps; steps >= 1 | Gradient solves and explicit tank steps | 9.646e0 | 1.159e1 |

## Solve a steady-state network

Make borrowed `Junction`, `FixedHead` and `Pipe` slices, then a `Network`.
Number the junctions first and the fixed-head nodes after them.
Positive pipe flow goes from `start` to `end`.
Positive demand leaves a junction. Negative demand is an inflow.
Pressure head is total head minus elevation.

For `gga_solve`, give a loss closure that returns `[h, dh/dq]`, solver `Options`, and mutable work, head and flow slices.
`pipe_loss` selects a `Law` and adds the minor loss of each pipe.
Use `work_len(junctions, pipes)` for the work slice. Give one head for each junction and one flow for each pipe.
The solver uses dense LDL^T factorisation with O(n^3) work. It is for small and medium networks.
No speed benchmark or maximum network size is claimed.

In this example, a reservoir (node 2) supplies two junctions (nodes 0 and 1) through two pipes.
All values are test numbers, not network design guidance. The work and result buffers belong to the caller.

```rust
use ricemath_fluid_network::{
    Error, FixedHead, Junction, Law, Network, Options, Pipe, gga_solve, pipe_loss,
};

fn main() -> Result<(), Error> {
    let junctions = [
        Junction {
            elevation: 0.0_f64,
            demand: 0.01,
        },
        Junction {
            elevation: 0.0,
            demand: 0.02,
        },
    ];
    let reservoirs = [FixedHead { head: 50.0 }];
    let pipe = Pipe {
        start: 2,
        end: 0,
        length: 100.0,
        diameter: 0.3,
        roughness: 130.0,
        minor_loss: 0.0,
        open: true,
    };
    let pipes = [
        pipe,
        Pipe {
            start: 0,
            end: 1,
            ..pipe
        },
    ];
    let network = Network {
        junctions: &junctions,
        fixed: &reservoirs,
        pipes: &pipes,
    };
    // work_len(2, 2) = 2 * (2 + 1) + 2 * 2 = 10.
    let mut work = [0.0; 10];
    let (mut heads, mut flows) = ([0.0; 2], [0.0; 2]);
    gga_solve(
        &network,
        |k, q| pipe_loss(Law::HazenWilliams, &pipes[k], q),
        &Options::standard(),
        &mut work,
        &mut heads,
        &mut flows,
    )?;
    assert!((flows[0] - 0.03).abs() < 1e-12);
    assert!((flows[1] - 0.02).abs() < 1e-12);
    let [loss, _] = pipe_loss(Law::HazenWilliams, &pipes[0], flows[0])?;
    assert!((heads[0] - (50.0 - loss)).abs() < 1e-10);
    Ok(())
}
```

See [tests/gga.rs](tests/gga.rs) for complete models and solver calls.

## Step tank levels over time

For `eps_run`, give `EpsModel`, `EpsBuffers` and `EpsResults`.
Demands use the pattern factor at the start of each step. Tank head is bottom elevation plus level.
The results keep heads and flows for each step. Levels include the initial and final values.
See [src/eps.rs](src/eps.rs) for buffer sizes and [tests/eps.rs](tests/eps.rs) for runnable models.
Tank updates use fixed steps and clamp levels to the limits of the caller.
Pipes stay open at tank limits. No intermediate tank event step occurs.

## Read an EPANET input file

Call `inp_counts`, make `InpTables` slices of exactly those lengths, then call `inp_read`.
The IDs borrow the input text.
The reader supports JUNCTIONS, RESERVOIRS, TANKS, PIPES and the UNITS and HEADLOSS options. It accepts TITLE.
It skips other sections. It does not apply patterns, tank volume curves or extra record fields.
[src/inp.rs](src/inp.rs) defines the full accepted subset. [tests/inp.rs](tests/inp.rs) has examples.

Values keep the units of the file. `flow_unit_factor` converts flows only.
Convert all other dimensions and law-specific roughness values to SI before you solve.
Reading a file is not a complete unit conversion.
This reader is not a full EPANET simulator and makes no compatibility claim.

## Errors

Functions return `Result` when validation or calculation can fail.
`InvalidInput` names the first invalid argument.
`NoValue` reports a result that is not finite in the selected type.
`Singular` identifies a failed pivot, for example a junction with no path to a fixed head.
`NoConvergence` records that the iterations are exhausted.
`Parse` gives an input line and a reason.
See [src/error.rs](src/error.rs) for the complete error enum.

Pump curves, emitters and pressure-driven demand are standalone calculations.
The network runs do not include pumps, valves, emitters, pressure-driven demand, controls or water quality.
The crate calculates hydraulic quantities from the data of the caller.
It does not assess network adequacy and contains no design limits.
Check the model and the results before real use.

## Accuracy and validation

[The validation report](docs/validation-report.json) records fixture replay for `f32` and `f64`.
Each record gives `rows`, `error_rows`, `x_rows` and `worst`.
`worst` is the error divided by `eps * scale + tiny`. It is not a relative error, a percentage or a physical accuracy bound.
The multiplier `k` of each fixture sets its acceptance bound.
See [PLAN.md](PLAN.md) for the scale definition, methods, fixture domains and validation limits.

Route O uses mpmath at 60 digits. Route S uses independent forms at 100 digits.
Route X uses independent float64 calculations from fluids, numpy or scipy where available.
Zero `x_rows` means no package comparison for that record.
Input parsing and extended-period runs have no package route X. Property tests are route P.
Fixture agreement does not prove accuracy for arbitrary real networks.

Run `nice -n 10 tools/gate.sh` for fixture integrity, specs, formatting, lints, Rust tests,
report reproduction, host `no_std` tests and documentation checks.
A passing run ends with `GATE GREEN`. Optional tools or targets can show as skipped.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (ctypes). Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library (`capi/`) with 71 functions: 35 for `f64`, 34 `_f32` twins and 2 error-code helpers. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with a JavaScript wrapper for Node and browsers. Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `fluidnetwork`, standard library only, `float32` and `float64`). Status: complete, not yet published. Install: `go get ricemath.com/fluid-network@latest`. Documentation: https://pkg.go.dev/ricemath.com/fluid-network. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (FFI::Platypus). Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel over the WebAssembly wrapper. Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows (XLL). Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (one MEX gateway). Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

No source paper or solver code was read.
The citations keep their recorded status in [PROVENANCE.md](PROVENANCE.md) and [spec/](spec/).
No upstream network solver code was ported.
[NOTICE](NOTICE) records third-party material used in design and validation.

Licensed under MIT OR Apache-2.0. Choose either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
