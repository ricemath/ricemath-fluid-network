# Solve steady-state pipe network heads and flows

Solve steady-state junction heads in m and pipe flows in m^3/s with the Todini-Pilati global
gradient method and dense LDL^T factorisation.

## Solve a reservoir feeding a junction

```rust
fn main() -> Result<(), ricemath_fluid_network::Error> {
    use ricemath_fluid_network::{
        FixedHead, Junction, Law, Network, Options, Pipe, gga_solve, pipe_loss, work_len,
    };
    // Synthetic SI model: junction 0, reservoir 1, positive flow toward junction.
    let junctions = [Junction {
        elevation: 0.0_f64,
        demand: 0.01,
    }];
    let fixed = [FixedHead { head: 50.0 }];
    let pipes = [Pipe {
        start: 1,
        end: 0,
        length: 100.0,
        diameter: 0.3,
        roughness: 130.0,
        minor_loss: 0.0,
        open: true,
    }];
    let net = Network {
        junctions: &junctions,
        fixed: &fixed,
        pipes: &pipes,
    };
    let mut work = vec![0.0; work_len(junctions.len(), pipes.len())];
    let (mut heads, mut flows) = ([0.0; 1], [0.0; 1]);
    gga_solve(
        &net,
        |k, q| pipe_loss(Law::HazenWilliams, &pipes[k], q),
        &Options::standard(),
        &mut work,
        &mut heads,
        &mut flows,
    )?;
    assert!((flows[0] - junctions[0].demand).abs() < 1e-12);
    assert!(heads[0] < fixed[0].head);
    Ok(())
}
```

## Supply finite inputs in SI units

| Input | Unit | Valid range |
|---|---|---|
| Junction elevation, demand; fixed head | m, m^3/s; m | Finite; negative demand means inflow |
| Pipes | SI, law-specific roughness | Network::check; valid distinct node indices |
| Options | Relative tolerance, iteration count | Positive finite tolerance; max_iterations > 0 |
| work; heads; flows | Float slots; m; m^3/s | At least work_len(nj,np); nj; np entries |

## Handle input and result errors

`InvalidInput` names invalid model, option or buffer data. `Singular` identifies a failed junction
pivot, including an island. `NoConvergence` reports exhausted iterations. `NoValue` reports
nonfinite arithmetic; loss-closure errors propagate. The example propagates errors with `?`.

## Interpret measured accuracy

| Function | f64 | f32 |
|---|---:|---:|
| gga_solve | 2.279e3 | 7.155e2 |

[Report](../validation-report.json) route O worst values measure error / (eps * scale + tiny), using
machine epsilon, fixture scale and smallest normal positive value. These are fixture measurements,
not relative errors or bounds for arbitrary inputs. See [validation
routes](../../PLAN.md#sources-and-validation-routes).

## Avoid unit and edge-input mistakes

Junctions precede fixed-head nodes. Positive flow goes from start to end; closed pipes carry zero
flow. The closure must return signed loss and its derivative. The example allocates caller buffers;
the crate allocates nothing. This dense solver targets small and medium networks. Pumps, valves and
pressure-driven demand are outside the built-in solve. See [the spec](../../spec/gga.yaml) and [API
documentation](../../src/gga.rs).

## Related

See [pipe-law selection](select-pipe-head-loss-law.md) and [extended-period
runs](run-extended-period-simulation.md), or choose another task in the [guide index](index.md).
