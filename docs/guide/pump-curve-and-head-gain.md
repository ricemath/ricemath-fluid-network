# Fit a pump curve and compute head gain

Fit a power-law pump curve h = h0 - r q^c from one or three points, then compute
pump head gain in m and its flow derivative with `pump_gain` using the speed
affinity laws. Flow is in m^3/s; relative speed is dimensionless.

## Fit a curve and evaluate head gain

These are synthetic test points, not pump data. The one-point quadratic uses
shutoff head 4/3 of the supplied head and zero head at twice the supplied flow;
this is a rule of this crate. Use three points when those data are available.

```rust
fn main() -> Result<(), ricemath_fluid_network::Error> {
    use ricemath_fluid_network::{pump_curve_one_point, pump_curve_three_points, pump_gain};
    // Synthetic points [flow in m^3/s, head in m]; speed is a dimensionless ratio.
    let curve = pump_curve_one_point(1.0_f64, 3.0)?;
    let fitted = pump_curve_three_points([[0.0_f64, 4.0], [1.0, 3.0], [2.0, 0.0]])?;
    let [head, slope] = pump_gain(fitted, 1.0, 1.0)?;
    println!("one-point curve = {curve:?}; fitted curve = {fitted:?}");
    println!("gain = {head} m; dh/dq = {slope} m/(m^3/s)");
    assert_eq!(head.to_bits(), 3.0_f64.to_bits());
    assert!(slope < 0.0);
    Ok(())
}
```

## Supply inputs in SI units

All values must be finite. These are API domains, not operating limits.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| flow, head (one point) | m^3/s, m | Both > 0 | InvalidInput: flow or head |
| points (three points) | [m^3/s, m] | q0 = 0; 0 < q1 < q2; h0 > h1 > h2 >= 0 | InvalidInput: points |
| curve [h0, r, c] | [m, m/(m^3/s)^c, dimensionless] | h0 > 0; r >= 0; c > 0 | InvalidInput: curve |
| speed | Dimensionless ratio | > 0 | InvalidInput: speed |
| q (gain call) | m^3/s | >= 0 | InvalidInput: q |

## Handle input and result errors

Propagate errors with `?`, as shown, or correct the argument named by
`Error::InvalidInput { name, reason }`. Validation follows signature order.
`Error::NoValue` means a nonfinite result, including an unrepresentable steep
curve coefficient or the zero-flow slope when c < 1. Check units and evaluation
point; consider f64 for f32 overflow. See [the error enum](../../src/error.rs).

## Interpret measured accuracy

[Validation report](../validation-report.json) route O worst values:

| Function | f64 | f32 |
|---|---:|---:|
| pump_curve_one_point | 9.600e-1 | 5.798e-1 |
| pump_curve_three_points | 1.081e1 | 1.230e1 |
| pump_gain | 1.166e0 | 1.108e0 |

Values are error / (eps * scale + tiny): machine epsilon, fixture scale and
smallest normal positive value. They are fixture measurements, not relative
errors, percentages or bounds for arbitrary inputs. See [validation routes](../../PLAN.md#sources-and-validation-routes).

## Avoid unit and edge-input mistakes

Speed is a ratio, not rpm. Reverse flow and zero speed are rejected. Gain can
be negative beyond the curve's zero-head flow; it is not clamped. The gain slope
is nonpositive. Nearly equal fitting flows can round together in f32 and fail
ordering checks; the fit uses ln_1p ratios to reduce cancellation. A nonfinite
f32 input is InvalidInput; a nonfinite result is NoValue.
Pumps are standalone calculations, not links in the built-in network solve.
See [the spec](../../spec/pump.yaml) and [scope cuts](../../PLAN.md#scope-of-release-01-decisions-the-owner-can-change).

## Related

Compute pipe losses with [Hazen-Williams](hazen-williams-head-loss.md),
[Darcy-Weisbach](darcy-weisbach-head-loss.md) or
[Chezy-Manning](manning-full-pipe-head-loss.md).
