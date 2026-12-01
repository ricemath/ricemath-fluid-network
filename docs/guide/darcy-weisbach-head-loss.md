# Compute Darcy-Weisbach pipe head loss

Compute Darcy-Weisbach head loss in m of water and its flow derivative from flow
in m^3/s, absolute roughness in m and kinematic viscosity in m^2/s.
The Darcy friction factor uses Hagen-Poiseuille laminar flow, a cubic Hermite
transition, and the Swamee-Jain turbulent correlation.

## Compute Reynolds number, friction factor and loss

These are synthetic test inputs, not suggested fluid or pipe properties.

```rust
fn main() -> Result<(), ricemath_fluid_network::Error> {
    use ricemath_fluid_network::{darcy_friction_factor, darcy_weisbach_loss, reynolds};
    // Synthetic inputs: q in m^3/s; length, diameter, absolute roughness in m.
    let (q, length, diameter, roughness, viscosity) = (0.01_f64, 100.0, 0.2, 0.0001, 1e-6);
    let re = reynolds(q, diameter, viscosity)?; // Kinematic viscosity in m^2/s.
    let f = darcy_friction_factor(re, roughness / diameter)?;
    let [h, slope] = darcy_weisbach_loss(q, length, diameter, roughness, viscosity)?;
    println!("Re = {re}; Darcy f = {f}; loss = {h} m; dh/dq = {slope} m/(m^3/s)");
    assert!(re > 0.0 && f > 0.0 && h > 0.0 && slope > 0.0);
    Ok(())
}
```

## Supply inputs in SI units

All inputs must be finite. These are API domains, not design limits.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| q | m^3/s | Any finite value, either sign | InvalidInput: q |
| length, diameter (inner) | m | > 0 | InvalidInput: named input |
| roughness (loss call) | m | >= 0 | InvalidInput: roughness |
| viscosity (kinematic) | m^2/s | > 0 | InvalidInput: viscosity |
| re (factor call) | Dimensionless | > 0 | InvalidInput: re |
| rel_roughness (factor call) | Dimensionless | >= 0 | InvalidInput: rel_roughness |

## Handle input and result errors

Propagate errors with `?`, as shown, or match `Error::InvalidInput { name, reason }`
and correct the first invalid argument in signature order. `Error::NoValue` means
a nonfinite result; check units and magnitudes and consider f64 for f32 overflow.
See [the error enum](../../src/error.rs).

## Interpret measured accuracy

[Validation report](../validation-report.json) route O worst values:

| Function | f64 | f32 |
|---|---:|---:|
| reynolds | 9.651e-1 | 9.168e-1 |
| darcy_friction_factor | 1.852e0 | 1.723e0 |
| darcy_weisbach_loss | 1.508e0 | 1.655e0 |

Values are error / (eps * scale + tiny): machine epsilon, fixture scale and
smallest normal positive value. They are fixture measurements, not relative
errors, percentages or bounds for arbitrary inputs. See [validation routes](../../PLAN.md#sources-and-validation-routes).

## Avoid unit and edge-input mistakes

Use kinematic viscosity, not dynamic viscosity in Pa s. Pass absolute roughness
to the loss call, and roughness / diameter to the factor call. This is the Darcy
factor, not the Fanning factor. The laminar branch includes Re <= 2000 and zero
flow; Swamee-Jain starts at Re >= 4000. The transition between them is a rule of
this crate, not Colebrook-White. At zero flow `reynolds` returns zero and the loss
call works, but the standalone friction-factor call rejects zero Re.
A nonfinite f32 input is InvalidInput; a nonfinite result is NoValue.
See [the spec](../../spec/darcy.yaml).

## Related

Compare [Hazen-Williams](hazen-williams-head-loss.md) and
[Chezy-Manning](manning-full-pipe-head-loss.md); add
[fitting loss](minor-loss-from-coefficient.md) with [`pipe_loss`](../../src/law.rs).
