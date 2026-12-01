# Step cylindrical tank levels and repeat demand patterns

Compute cylindrical tank area in m^2, water volume in m^3 and level in m with explicit Euler mass
balance; select a repeating demand-pattern multiplier from time in s.

## Compute area, volume, level and pattern factor

```rust
fn main() -> Result<(), ricemath_fluid_network::Error> {
    use ricemath_fluid_network::{Tank, pattern_factor, tank_area, tank_step, tank_volume};
    // Synthetic dimensions in m, inflow in m^3/s and time in s.
    let tank = Tank {
        elevation: 30.0_f64,
        init_level: 2.0,
        min_level: 0.5,
        max_level: 5.0,
        diameter: 10.0,
    };
    let area = tank_area(&tank)?;
    let volume = tank_volume(&tank, tank.init_level)?;
    let level = tank_step(&tank, tank.init_level, 0.01, 60.0)?;
    assert!(area > 0.0 && volume > 0.0 && level > tank.init_level);
    assert_eq!(
        pattern_factor(&[1.0_f64, 2.0], 60.0, 120.0)?.to_bits(),
        1.0_f64.to_bits()
    );
    Ok(())
}
```

## Supply finite inputs in SI units

| Input | Unit | Valid range |
|---|---|---|
| Tank elevation, levels, diameter | m | Finite; diameter > 0; 0 <= min <= init <= max |
| level; inflow; dt | m; m^3/s; s | min <= level <= max; inflow finite; dt > 0 |
| factors; step; time | Dimensionless; s; s | Nonempty finite factors >= 0; step > 0; time >= 0 |

## Handle input and result errors

`InvalidInput` names a tank field or invalid level, inflow, dt, factors, step or time. `NoValue`
reports a nonfinite result. The example propagates errors with `?`.

## Interpret measured accuracy

| Function | f64 | f32 |
|---|---:|---:|
| tank_area | 0.000e0 | 3.200e-1 |
| tank_volume | 0.000e0 | 3.200e-1 |
| tank_step | 1.667e-1 | 4.501e-1 |
| pattern_factor | 0.000e0 | 0.000e0 |

[Report](../validation-report.json) route O worst values measure error / (eps * scale + tiny), using
machine epsilon, fixture scale and smallest normal positive value. These are fixture measurements,
not relative errors or bounds for arbitrary inputs. See [validation
routes](../../PLAN.md#sources-and-validation-routes).

## Avoid unit and edge-input mistakes

Level is depth above the bottom; total head adds elevation. Positive inflow fills the tank. Updates
clamp to caller limits. Volume is area times level, without an extra minimum-volume offset. Pattern
indexing uses floor(time/step) and repeats; use f64 when long times exceed f32 index resolution. See
[the spec](../../spec/tank.yaml) and [API documentation](../../src/tank.rs).

## Related

See [extended-period run](run-extended-period-simulation.md), or choose another task in the [guide
index](index.md).
