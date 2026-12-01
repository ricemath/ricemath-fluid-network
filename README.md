# ricemath-fluid-network

Hydraulics of water pipe networks in Rust for `f32` and `f64`: Hazen-Williams, Darcy-Weisbach and
Chezy-Manning head losses with their derivatives, minor losses, pump curves (one point, three points, speed
by the affinity laws), emitters and pressure-driven demand, the steady-state solve of a network of
junctions, fixed-head nodes and pipes by the global gradient method of Todini and Pilati, tanks and demand
patterns for an extended-period run, and a reader for the core sections of the EPANET input format.
`no_std`, no allocation (the solvers work in caller slices), no unsafe code, results bit-identical on every
platform (all transcendental math through `libm`).

## Pure mechanics, no design check

The crate computes a hydraulic model. It does not check a pipe, a pump or a pressure against a design
standard or a utility rule, and it holds no such limit. Network data (pipes, demands, curves, patterns) are
inputs from the caller. The results are only as correct as the model and the data; an engineer checks every
result that is used for a real system.

## Status: 0.1 ready for the owner

Release 0.1 is ready for the owner's decision. Nothing is on crates.io yet; the crate keeps
`publish = false`. See the [release checklist](docs/release-checklist-0.1.md).

Every function is checked against mpmath at 60 digits and an independent second calculation at 100
digits, and, where an independent package gives the value, against `fluids`, numpy and scipy in float64.

```rust
use ricemath_fluid_network::headloss::hazen_williams_loss;

// Test numbers: 0.1 m^3/s in 1000 m of 0.3 m pipe, C = 130.
let [h, slope] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0).unwrap();
assert!((h - 6.43258).abs() < 1e-5);
assert!(slope > 0.0);
```

Units: SI (m, m^3/s, s; heads in m of water). The input file reader gives the values of the file in the
units that the file names; `inp::flow_unit_factor` converts flows.

A reservoir (node 2) supplies two junctions (nodes 0 and 1) through two pipes. All values
below are test numbers, not network design guidance. Work and result buffers belong to the caller.

```rust
use ricemath_fluid_network::{
    Error, FixedHead, Junction, Law, Network, Options, Pipe, gga_solve, pipe_loss,
};

fn main() -> Result<(), Error> {
    let junctions = [
        Junction { elevation: 0.0_f64, demand: 0.01 },
        Junction { elevation: 0.0, demand: 0.02 },
    ];
    let reservoirs = [FixedHead { head: 50.0 }];
    let pipe = Pipe {
        start: 2, end: 0, length: 100.0, diameter: 0.3,
        roughness: 130.0, minor_loss: 0.0, open: true,
    };
    let pipes = [pipe, Pipe { start: 0, end: 1, ..pipe }];
    let network = Network { junctions: &junctions, fixed: &reservoirs, pipes: &pipes };
    // work_len(2, 2) = 2 * (2 + 1) + 2 * 2 = 10.
    let mut work = [0.0; 10];
    let (mut heads, mut flows) = ([0.0; 2], [0.0; 2]);
    gga_solve(
        &network, |k, q| pipe_loss(Law::HazenWilliams, &pipes[k], q),
        &Options::standard(), &mut work, &mut heads, &mut flows,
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

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
