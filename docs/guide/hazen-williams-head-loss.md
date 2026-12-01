# Compute Hazen-Williams pipe head loss

Compute Hazen-Williams head loss in m of water and its flow derivative from pipe
flow in m^3/s with `hazen_williams_loss`. The SI velocity form uses C and the
exact exponent 1/0.54. `hazen_williams_resistance` gives r for h = r |q|^n at positive q.

## Compute loss and resistance

These are synthetic test inputs, not suggested pipe properties.

```rust
fn main() -> Result<(), ricemath_fluid_network::Error> {
    use ricemath_fluid_network::{hazen_williams_loss, hazen_williams_resistance};
    // Synthetic inputs: q = 0.1 m^3/s, length = 1000 m, diameter = 0.3 m, C = 130.
    let [h, slope] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0)?;
    let r = hazen_williams_resistance(1000.0_f64, 0.3, 130.0)?;
    println!("loss = {h} m; dh/dq = {slope} m/(m^3/s); resistance = {r}");
    assert!(h > 0.0 && slope > 0.0 && r > 0.0);
    Ok(())
}
```

## Supply inputs in SI units

All inputs must be finite. These are API domains, not design limits.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| q (loss only) | m^3/s | Any finite value, either sign | InvalidInput: q |
| length | m | > 0 | InvalidInput: length |
| diameter (inner) | m | > 0 | InvalidInput: diameter |
| c (C) | Dimensionless | > 0 | InvalidInput: c |

## Handle input and result errors

The example propagates errors with `?`. On `Error::InvalidInput { name, reason }`,
correct the named argument; the first invalid argument in signature order is reported.
`Error::NoValue` means a result is not finite in the selected type. Check input
magnitudes and units; consider f64 if a valid calculation exceeds f32 range.
See [the error enum](../../src/error.rs).

## Interpret measured accuracy

[Validation report](../validation-report.json) route O worst values:

| Function | f64 | f32 |
|---|---:|---:|
| hazen_williams_loss | 2.781e1 | 7.305e0 |
| hazen_williams_resistance | 3.610e1 | 6.008e0 |

Each value is error / (eps * scale + tiny), not a relative error or percentage.
Here eps is machine epsilon, scale is the fixture scale, and tiny is the smallest
normal positive value. These are fixture measurements, not bounds for arbitrary inputs.
See [validation routes and scales](../../PLAN.md#sources-and-validation-routes).

## Avoid unit and edge-input mistakes

Use m for diameter, not mm. C is not Manning n or absolute roughness.
Loss follows the sign of q; slope is even. At zero flow both are zero.
The rounded Hazen-Williams form differs from this velocity form; see
[the spec](../../spec/headloss.yaml). For small diameters, f32 resistance can
overflow even when the direct loss calculation succeeds. A nonfinite f32 input
is InvalidInput; a nonfinite result is NoValue.

## Related

Use [Darcy-Weisbach](darcy-weisbach-head-loss.md) when supplying viscosity,
[Chezy-Manning](manning-full-pipe-head-loss.md) for n, or
[minor loss](minor-loss-from-coefficient.md) for fittings.
[`pipe_loss`](../../src/law.rs) combines a pipe law with fitting loss.
