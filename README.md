# ricemath-fluid-network

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 21:20:58 UTC
Development branch: `dev-001`
Commits main..dev-001: 105
Commits to the 500 close: 395

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 107 | 1 | 0 | 1 |

Last 10 merged tasks:
- None recorded.

In work now:
- `FNET-PYTHON-PYO3-PYRMFLUIDNETWORK-3`

Last cycle close: none recorded.
<!-- factory-progress:end -->
Compute water pipe network hydraulics in Rust: head loss and head in m of water, flow in
m^3/s, and tank level in m. Methods include Hazen-Williams, Darcy-Weisbach, Chezy-Manning
and the Todini-Pilati global gradient method.

The numerical modules are implemented. This checkout is version `0.1.0`, with publishing
disabled (`publish = false`). It supports `f32` and `f64`, uses caller-owned slices without
allocation, and forbids unsafe code. Its only dependency is `libm`.

A pure Go port of every function is in `go/` (package `fluidnetwork`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## Status: 0.1 ready for the owner

Release 0.1 is ready for the owner's decision. Nothing is on crates.io yet; the crate keeps
`publish = false`. See the [release checklist](docs/release-checklist-0.1.md).

## Add the crate to a Rust project

Use a local checkout dependency until a package is published. Replace the path below with
the checkout path on your machine:

```toml
[dependencies]
ricemath-fluid-network = { path = "/path/to/checkout" }
```

For `no_std`, set `default-features = false` on that dependency. The default feature is
`std`. The declared minimum Rust version is `1.85`; this is not a claim of a tested build
on that toolchain. Transcendental math goes through `libm` via the sealed `Float` trait.

## Compute Hazen-Williams head loss and its derivative

Import functions directly from the crate root or from their modules. This example uses
synthetic test inputs. Head loss follows the sign of flow; the derivative is even in flow.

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

The exact example runs in [tests/doc_examples.rs](tests/doc_examples.rs). Change the flow
suffix to `_f32` to select single precision. Lengths and diameters are in m; kinematic
viscosity is in m^2/s. Pressure arguments are pressure heads in m, not pressures in Pa.

## Solve a two-junction network

A reservoir (node 2) supplies two junctions (nodes 0 and 1) through two pipes. All values
below are test numbers, not network design guidance. Work and result buffers belong to the caller.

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

## Functions

The 22 release functions are listed below; shared model checks, work sizing and the linear solver
are documented in the API. Summaries and domains are shortened from `spec/*.yaml`; all numeric
arguments must be finite. L is length and d is diameter.

Errors are the largest route O `worst` values from [the validation report](docs/validation-report.json),
in units of each fixture row's `eps * scale + tiny` (not relative errors or percentages).
`eps` is the type's machine epsilon, `scale` is the row scale and `tiny` is its smallest normal
positive value. These are measured fixture results, not bounds for arbitrary inputs.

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

## [Find a function by quantity and method](docs/guide/index.md)

All functions below are available at the crate root. Links open their source documentation;
run `cargo doc --offline --locked --no-deps --open` for signatures, domains and errors.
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
`Network::check`, `Tank::check` and `Options::check` validate inputs;
`Network::nodes` counts nodes; `Options::standard` supplies solver defaults.
The module-only [`linalg::ldlt_solve`](src/linalg.rs) solves a dense symmetric positive
definite system in place; its units follow the caller's matrix and right-hand side.

## Solve steady-state flows or step tank levels

Build borrowed `Junction`, `FixedHead` and `Pipe` slices, then a `Network`. Number junctions
first and fixed-head nodes after them. Positive pipe flow runs from `start` to `end`.
Positive demand leaves a junction; negative demand is an inflow. Pressure head is total
head minus elevation.

For `gga_solve`, supply a loss closure returning `[h, dh/dq]`, solver `Options`, and mutable
work, head and flow slices. `pipe_loss` selects a `Law` and includes each pipe's minor loss.
Use `work_len(junctions, pipes)` for workspace, one head per junction and one flow per pipe.
See [tests/gga.rs](tests/gga.rs) for complete model construction and solver calls.
The solver uses dense LDL^T factorisation with O(n^3) work; it targets small and medium
networks. No speed benchmark or maximum supported network size is claimed.

For `eps_run`, provide `EpsModel`, `EpsBuffers` and `EpsResults`. Demands use the pattern
factor at each step's start. Tank head is bottom elevation plus level. Results store heads
and flows by step; levels include initial and final values. See [src/eps.rs](src/eps.rs)
for buffer sizes and [tests/eps.rs](tests/eps.rs) for runnable models.
Tank updates use fixed steps and clamp levels to caller limits. Pipes stay open at tank
limits; no intermediate tank event step is taken.

## Read an EPANET input file without changing its units

Call `inp_counts`, prepare `InpTables` slices of exactly those lengths, then call
`inp_read`. IDs borrow the input text. The reader supports JUNCTIONS, RESERVOIRS, TANKS,
PIPES and the UNITS and HEADLOSS options; TITLE is accepted. Other sections are skipped.
Patterns, tank volume curves and extra record fields are not applied. The full accepted
subset is defined in [src/inp.rs](src/inp.rs); examples are in [tests/inp.rs](tests/inp.rs).

Values keep file units. `flow_unit_factor` converts flows only. Convert all other dimensions
and law-specific roughness values to SI before solving; reading a file is not a complete
unit conversion. This reader is not a full EPANET simulator or compatibility claim.

## Interpret results and handle errors

Functions return `Result` where validation or computation can fail. `InvalidInput` names
the first invalid argument; `NoValue` reports a result not finite in the selected type.
`Singular` identifies a failed pivot, including a junction without a path to a fixed head.
`NoConvergence` records exhausted iterations. `Parse` gives an input line and reason.
See [src/error.rs](src/error.rs) for the complete error enum.

Pump curves, emitters and pressure-driven demand are standalone calculations. The built-in
network runs do not integrate pumps, valves, emitters, pressure-driven demand, controls or
water quality. The crate computes hydraulic quantities from caller data. It does not assess
network adequacy or contain design limits. Check the model and results before real use.

## Check numerical agreement and validation coverage

[The validation report](docs/validation-report.json) records fixture replay for `f32` and
`f64`. Each record gives `rows`, `error_rows`, `x_rows` and `worst`. `worst` is error divided
by `eps * scale + tiny`; it is not a relative error, percentage or physical accuracy bound.
Each fixture's multiplier `k` defines its acceptance bound. See [PLAN.md](PLAN.md) for the
scale definition, methods, fixture domains and validation limits.

Route O uses mpmath at 60 digits; route S uses independent forms at 100 digits. Route X
uses independent float64 calculations from fluids, numpy or scipy where available.
Zero `x_rows` means no package comparison for that record. Input parsing and extended-period
runs have no package route X; property tests form route P. Fixture agreement does not
establish accuracy for arbitrary real networks. No source paper or solver code was read;
citations retain their recorded status in [PROVENANCE.md](PROVENANCE.md) and [spec/](spec/).

Run `nice -n 10 tools/gate.sh` for fixture integrity, specs, formatting, lints, Rust tests,
report reproduction, host `no_std` tests and documentation checks. A passing run ends with
`GATE GREEN`; optional tools or targets can be reported as skipped.

## C library

The crate `capi/` exports 71 C functions (35 for `f64`, 34 `_f32` twins and 2 error-code helpers) that
call the functions of this crate and return their results by pointer. It is not published. See
[docs/c-api.md](docs/c-api.md) to build, link and call it.

## JavaScript and WebAssembly

The private, unpublished WebAssembly package in `wasm/` has a JavaScript wrapper for Node and browsers.
See [docs/wasm.md](docs/wasm.md) for build instructions, call rules and a Node example checked by the gate.

- [Excel add-in](docs/excel.md)
- MATLAB/Octave functions: [docs/matlab.md](docs/matlab.md)
- [Excel XLL](docs/excel-xll.md)

## Python

The package `ricemath_fluid_network` in `python/` uses ctypes to call the C library. It is not published.
See [docs/python.md](docs/python.md) for setup, the API, threads and a checked example.
The unpublished Perl binding in `perl/` uses FFI::Platypus and the C library; see [docs/perl.md](docs/perl.md).

## Use the licence and provenance records

Licensed under MIT OR Apache-2.0; choose either [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE). [NOTICE](NOTICE) records third-party material used in design
and validation. No upstream network solver code was ported.
