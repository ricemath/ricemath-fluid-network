# Run an extended-period hydraulic simulation

Compute pipe network heads and tank levels in m and flows in m^3/s over time in s with fixed-step
extended-period simulation, demand patterns and explicit tank mass balance.

## Run patterned demands from a tank

```rust
fn main() -> Result<(), ricemath_fluid_network::Error> {
    use ricemath_fluid_network::{
        EpsBuffers, EpsModel, EpsResults, FixedHead, Junction, Law, Options, Pipe, Tank, eps_run,
        work_len,
    };
    // Synthetic SI model: junction 0 and supplying tank 1; two hydraulic steps.
    let junctions = [Junction {
        elevation: 0.0_f64,
        demand: 0.01,
    }];
    let tanks = [Tank {
        elevation: 30.0,
        init_level: 2.0,
        min_level: 0.5,
        max_level: 5.0,
        diameter: 10.0,
    }];
    let pipes = [Pipe {
        start: 1,
        end: 0,
        length: 100.0,
        diameter: 0.3,
        roughness: 130.0,
        minor_loss: 0.0,
        open: true,
    }];
    let model = EpsModel {
        junctions: &junctions,
        reservoirs: &[],
        tanks: &tanks,
        pipes: &pipes,
        law: Law::HazenWilliams,
        pattern: &[1.0, 2.0],
        pattern_step: 60.0,
        hydraulic_step: 60.0,
        steps: 2,
    };
    let mut work = vec![0.0; work_len(junctions.len(), pipes.len())];
    let mut scratch_junctions = junctions;
    let mut fixed = [FixedHead { head: 0.0 }; 1];
    let (mut heads, mut flows, mut levels) = ([0.0; 2], [0.0; 2], [0.0; 3]);
    eps_run(
        &model,
        &Options::standard(),
        EpsBuffers {
            work: &mut work,
            junctions: &mut scratch_junctions,
            fixed: &mut fixed,
        },
        EpsResults {
            heads: &mut heads,
            flows: &mut flows,
            levels: &mut levels,
        },
    )?;
    assert!(flows[1] > flows[0]);
    assert!(levels[2] < levels[1] && levels[1] < levels[0]);
    Ok(())
}
```

## Supply finite inputs in SI units

| Input | Unit | Valid range |
|---|---|---|
| Network and tanks | m, m^3/s; law-specific roughness | Network::check and Tank::check rules |
| pattern; pattern_step; hydraulic_step; steps | Dimensionless; s; s; count | Nonempty finite factors >= 0; finite steps > 0; count >= 1 |
| Buffers | Float/model slots | work_len(nj,np); nj junctions; nr+nt fixed heads |
| Results | Heads m; flows m^3/s; levels m | steps*nj; steps*np; (steps+1)*nt entries |

## Handle input and result errors

`InvalidInput` identifies invalid model, options or buffer/result data by name. `Singular`,
`NoConvergence` and `NoValue` propagate from hydraulic calculations. The example propagates errors
with `?`.

## Interpret measured accuracy

| Function | f64 | f32 |
|---|---:|---:|
| eps_run | 9.646e0 | 1.159e1 |

[Report](../validation-report.json) route O worst values measure error / (eps * scale + tiny), using
machine epsilon, fixture scale and smallest normal positive value. These are fixture measurements,
not relative errors or bounds for arbitrary inputs. See [validation
routes](../../PLAN.md#sources-and-validation-routes).

## Avoid unit and edge-input mistakes

Node order is junctions, reservoirs, tanks. Head and flow rows use step-major order; levels include
the initial and final values. Demand uses the pattern at step start. Tank heads are elevation plus
level. Levels clamp without intermediate event steps; pipes stay open at limits. No independent
package comparison is recorded for extended-period runs. Pumps, valves, controls and water quality
are outside this model. See [the spec](../../spec/eps.yaml) and [API
documentation](../../src/eps.rs).

## Related

See [tank levels and patterns](tank-levels-and-demand-patterns.md) and [steady-state
solving](solve-steady-state-network.md), or choose another task in the [guide index](index.md).
