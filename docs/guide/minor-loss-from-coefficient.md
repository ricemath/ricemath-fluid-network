# Compute fitting head loss from a minor-loss coefficient

Compute minor (local or fitting) head loss in m of water from a dimensionless
coefficient K and flow in m^3/s with `minor_loss`. It returns loss and its flow
derivative using K v |v| / (2g), with velocity from the full circular pipe area.

## Compute fitting loss and its derivative

These are synthetic test inputs, not a suggested fitting coefficient.

```rust
fn main() -> Result<(), ricemath_fluid_network::Error> {
    use ricemath_fluid_network::minor_loss;
    // Synthetic inputs: q = 0.1 m^3/s, diameter = 0.3 m, dimensionless K = 2.
    let [h, slope] = minor_loss(0.1_f64, 0.3, 2.0)?;
    println!("fitting loss = {h} m; dh/dq = {slope} m/(m^3/s)");
    assert!(h > 0.0 && slope > 0.0);
    Ok(())
}
```

## Supply inputs in SI units

All inputs must be finite. These are API domains, not design limits.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| q | m^3/s | Any finite value, either sign | InvalidInput: q |
| diameter (inner) | m | > 0 | InvalidInput: diameter |
| k (K) | Dimensionless | >= 0 | InvalidInput: k |

## Handle input and result errors

Use `?` as shown, or match `Error::InvalidInput { name, reason }` and correct the
first invalid argument in signature order. `Error::NoValue` means a result is
not finite in the selected type. Check units and magnitudes; consider f64 if f32
cannot represent the result. See [the error enum](../../src/error.rs).

## Interpret measured accuracy

[Validation report](../validation-report.json) route O worst values:

| Function | f64 | f32 |
|---|---:|---:|
| minor_loss | 1.846e0 | 1.763e0 |

Values are error / (eps * scale + tiny): machine epsilon, fixture scale and
smallest normal positive value. These fixture measurements are not relative
errors, percentages or bounds for arbitrary inputs. See [validation routes](../../PLAN.md#sources-and-validation-routes).

## Avoid unit and edge-input mistakes

K is not an equivalent length. Supply the diameter associated with the velocity
used to define your coefficient, in m. This call computes fitting loss alone.
Loss follows q's sign; slope is even. At zero flow both outputs are zero.
K = 0 gives zero loss and slope for the tested inputs. A nonfinite f32 input is
InvalidInput; a nonfinite result is NoValue. See [the spec](../../spec/minor.yaml).

## Related

Combine fittings and [Hazen-Williams](hazen-williams-head-loss.md),
[Darcy-Weisbach](darcy-weisbach-head-loss.md), or
[Chezy-Manning](manning-full-pipe-head-loss.md) using [`pipe_loss`](../../src/law.rs).
For head gain rather than fitting loss, see [pump curves](pump-curve-and-head-gain.md).
