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

## Status: started, nothing published

The repository is seeded: the float trait, the error type, the model types, the LDL^T solver, the
Hazen-Williams module, the oracle fixtures of every planned function and the gate. The SkyBuild factory
writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false`.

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

## Functions

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
