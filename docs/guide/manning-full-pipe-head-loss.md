# Compute Chezy-Manning head loss in a full pipe

Compute Chezy-Manning (Manning) head loss in m of water and its flow derivative
for a full circular pipe using `manning_loss`, flow in m^3/s and n in s/m^(1/3).
The velocity form uses hydraulic radius R = diameter / 4.

## Compute loss from Manning n

These are synthetic test inputs, not suggested pipe properties.

```rust
fn main() -> Result<(), ricemath_fluid_network::Error> {
    use ricemath_fluid_network::manning_loss;
    // Synthetic inputs: q = 0.1 m^3/s, length = 100 m, diameter = 0.3 m.
    let [h, slope] = manning_loss(0.1_f64, 100.0, 0.3, 0.013)?; // n in s/m^(1/3).
    println!("loss = {h} m; dh/dq = {slope} m/(m^3/s)");
    assert!(h > 0.0 && slope > 0.0);
    Ok(())
}
```

## Supply inputs in SI units

All inputs must be finite. These are API domains, not design limits.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| q | m^3/s | Any finite value, either sign | InvalidInput: q |
| length | m | > 0 | InvalidInput: length |
| diameter (inner) | m | > 0 | InvalidInput: diameter |
| n | s/m^(1/3) | > 0 | InvalidInput: n |

## Handle input and result errors

Use `?` as shown, or match `Error::InvalidInput { name, reason }` and correct the
named argument. Checks follow signature order. `Error::NoValue` means a result
is not finite in the selected type. Check units and magnitudes; consider f64
when f32 cannot represent the result. See [the error enum](../../src/error.rs).

## Interpret measured accuracy

[Validation report](../validation-report.json) route O worst values:

| Function | f64 | f32 |
|---|---:|---:|
| manning_loss | 3.484e0 | 3.277e0 |

Values are error / (eps * scale + tiny): machine epsilon, fixture scale and
smallest normal positive value. These fixture measurements are not relative
errors, percentages or bounds for arbitrary inputs. See [validation routes](../../PLAN.md#sources-and-validation-routes).

## Avoid unit and edge-input mistakes

Use the inner diameter in m. Do not pass Hazen-Williams C as n. This function
assumes a full circular pipe; it does not compute partially filled channel flow.
Loss follows q's sign and slope is even. Both are zero at zero flow.
Loss is quadratic in flow and in n. A nonfinite f32 input is InvalidInput;
a nonfinite result is NoValue. See [the spec](../../spec/manning.yaml).

## Related

Use [Hazen-Williams](hazen-williams-head-loss.md) for C or
[Darcy-Weisbach](darcy-weisbach-head-loss.md) for viscosity and roughness.
Add [fitting loss](minor-loss-from-coefficient.md) with [`pipe_loss`](../../src/law.rs).
