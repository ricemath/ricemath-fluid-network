# Compute emitter flow and pressure-driven demand

Compute emitter (orifice) flow and Wagner-Shamir-Marks pressure-driven demand in m^3/s from pressure head in m, with derivatives in (m^3/s)/m.

## Compute outflow and its pressure derivative

```rust
fn main() -> Result<(), ricemath_fluid_network::Error> {
    use ricemath_fluid_network::{emitter_flow, pressure_demand};
    // Synthetic inputs: coefficient in (m^3/s)/m^exponent; pressure heads in m.
    let [flow, slope] = emitter_flow(0.001_f64, 0.5, 25.0)?;
    let [demand, _] = pressure_demand(0.01_f64, 0.0, 25.0, 25.0, 0.5)?;
    assert!(flow > 0.0 && slope > 0.0);
    assert_eq!(demand.to_bits(), 0.01_f64.to_bits());
    assert_eq!(emitter_flow(0.001_f64, 0.5, -1.0)?, [0.0; 2]);
    Ok(())
}
```

## Supply finite inputs in SI units

| Input | Unit | Valid range |
|---|---|---|
| coefficient; required demand | (m^3/s)/m^exponent; m^3/s | >= 0 |
| exponent | Dimensionless | > 0 |
| p_min, p_required, pressure | m of pressure head | Finite; p_required > p_min |

## Handle input and result errors

`InvalidInput` names the first invalid argument. `NoValue` reports a nonfinite result. The example propagates errors with `?`.

## Interpret measured accuracy

| Function | f64 | f32 |
|---|---:|---:|
| emitter_flow | 9.273e-1 | 6.941e-1 |
| pressure_demand | 1.172e0 | 8.906e-1 |

[Report](../validation-report.json) route O worst values measure error / (eps * scale + tiny), using
machine epsilon, fixture scale and smallest normal positive value. These are fixture measurements,
not relative errors or bounds for arbitrary inputs. See [validation routes](../../PLAN.md#sources-and-validation-routes).

## Avoid unit and edge-input mistakes

Use head minus elevation, not pressure in Pa. Emitters return zero flow and slope at nonpositive head. Demand is zero at or below p_min, full at or above p_required; endpoint slopes are zero. These functions are standalone; built-in network solves do not integrate them. See [the spec](../../spec/demand.yaml) and [API documentation](../../src/demand.rs).

## Related

See [steady-state solve](solve-steady-state-network.md), or choose another task in the [guide index](index.md).
