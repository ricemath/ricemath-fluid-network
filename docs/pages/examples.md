# Worked examples

These examples use test numbers to show calculations from different parts of the library.

## Find the head lost in a pipe

A flow of 0.1 m^3/s passes through 1000 m of pipe with an inside diameter of 0.3 m and a Hazen-Williams C value of 130. The function returns head loss in m and slope in m per m^3/s.

```rust
use ricemath_fluid_network::hazen_williams_loss;

let [h, slope] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0)?;
println!("h = {h:.3} m, slope = {slope:.1}");
```

```python
import pyrmathfluidnetwork as fn

h, slope = fn.hazen_williams_loss(0.1, 1000.0, 0.3, 130.0)
print(f"h = {h:.3f} m, slope = {slope:.1f}")
```

```text
h = 6.433 m, slope = 119.1
```

The result gives the head the flow loses along this pipe.

## Find a pump's head gain

A pump has a measured operating point of 0.05 m^3/s at 30 m head. Find its gain at 0.03 m^3/s at full speed.

```rust
use ricemath_fluid_network::{pump_curve_one_point, pump_gain};

let curve = pump_curve_one_point(0.05_f64, 30.0)?;
let [h, slope] = pump_gain(curve, 1.0, 0.03)?;
println!("gain = {h:.2} m, slope = {slope:.1}");
```

```python
import pyrmathfluidnetwork as fn

curve = fn.pump_curve_one_point(0.05, 30.0)
h, slope = fn.pump_gain(curve, 1.0, 0.03)
print(f"gain = {h:.2f} m, slope = {slope:.1f}")
```

```text
gain = 36.40 m, slope = -240.0
```

The result gives the head this pump model adds at the chosen flow.

## Get a repeating demand factor

A pattern has three one-hour factors: 0.6, 1.0 and 1.4. At 5400 s, the current factor is the second value.

```rust
use ricemath_fluid_network::pattern_factor;

let factors = [0.6_f64, 1.0, 1.4];
let factor = pattern_factor(&factors, 3600.0, 5400.0)?;
println!("factor = {factor}");
```

```python
import pyrmathfluidnetwork as fn

factor = fn.pattern_factor([0.6, 1.0, 1.4], 3600.0, 5400.0)
print(f"factor = {factor:g}")
```

```text
factor = 1
```

The factor scales the demand for the current time step.
