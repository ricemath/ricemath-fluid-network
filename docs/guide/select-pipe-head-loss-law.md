# Select a pipe head loss law and include fittings

Compute combined pipe and fitting head loss in m of water and dh/dq in m/(m^3/s) with
Hazen-Williams, Darcy-Weisbach or Chezy-Manning using pipe_loss.

## Add major and minor head loss

```rust
fn main() -> Result<(), ricemath_fluid_network::Error> {
    use ricemath_fluid_network::{Law, Pipe, hazen_williams_loss, pipe_loss};
    // Synthetic pipe: length/diameter in m; C and fitting K dimensionless.
    let pipe = Pipe {
        start: 0,
        end: 1,
        length: 100.0_f64,
        diameter: 0.3,
        roughness: 130.0,
        minor_loss: 2.0,
        open: true,
    };
    let [total, slope] = pipe_loss(Law::HazenWilliams, &pipe, 0.1)?;
    let [major, _] = hazen_williams_loss(0.1, pipe.length, pipe.diameter, pipe.roughness)?;
    assert!(total > major && slope > 0.0);
    Ok(())
}
```

## Supply finite inputs in SI units

| Input | Unit | Valid range |
|---|---|---|
| length, inner diameter | m | > 0 |
| roughness | C dimensionless; absolute roughness m; Manning n s/m^(1/3) | > 0 for every Law |
| minor_loss; q | Dimensionless K; m^3/s | K >= 0; q finite, either sign |
| DarcyWeisbach viscosity | m^2/s | > 0 |

## Handle input and result errors

`InvalidInput` names law for invalid viscosity, pipe for invalid dimensions or coefficients, or q
for nonfinite flow. `NoValue` reports a nonfinite result. The example propagates errors with `?`.

## Interpret measured accuracy

| Function | f64 | f32 |
|---|---:|---:|
| pipe_loss | 1.176e1 | 3.546e0 |

[Report](../validation-report.json) route O worst values measure error / (eps * scale + tiny), using
machine epsilon, fixture scale and smallest normal positive value. These are fixture measurements,
not relative errors or bounds for arbitrary inputs. See [validation
routes](../../PLAN.md#sources-and-validation-routes).

## Avoid unit and edge-input mistakes

Change roughness units when changing Law. This wrapper requires positive roughness even though the
standalone Darcy function accepts zero. It ignores node indices and open status: a closed pipe is
handled by the solver. K = 0 returns the major law unchanged. See [the spec](../../spec/law.yaml)
and [API documentation](../../src/law.rs).

## Related

See [Hazen-Williams](hazen-williams-head-loss.md), [Darcy-Weisbach](darcy-weisbach-head-loss.md),
[Chezy-Manning](manning-full-pipe-head-loss.md) and [fittings](minor-loss-from-coefficient.md), or
choose another task in the [guide index](index.md).
