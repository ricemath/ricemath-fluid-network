# pyrmathfluidnetwork

This package calculates the hydraulics of water pipe networks in Python.
It gives head loss and head in m of water, flow in m^3/s and tank level in m.
It is for engineers and developers who model water distribution systems.
It uses the Hazen-Williams, Darcy-Weisbach and Chezy-Manning head loss methods and the Todini-Pilati global gradient method.

## Install

```sh
pip install pyrmathfluidnetwork
```

The package requires Python 3.11 or newer.
Each wheel uses the stable ABI (abi3), so one wheel serves every CPython from 3.11.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux)
- macOS x86_64 and arm64
- Windows AMD64

A wheel has no runtime dependency. It holds the compiled library of the Rust core.

Read the [install guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathfluidnetwork as fn

# Hazen-Williams head loss of one pipe: flow 0.05 m^3/s, length 100 m, diameter 0.2 m, C = 130.
loss, slope = fn.hazen_williams_loss(0.05, 100.0, 0.2, 130.0)
print(f"head loss: {loss:.6f} m")

# Reynolds number: velocity 0.05 m/s, diameter 0.2 m, kinematic viscosity 1e-6 m^2/s.
print(f"Reynolds number: {fn.reynolds(0.05, 0.2, 1.0e-6):.1f}")

# An invalid input raises an exception with the field name and the reason.
try:
    fn.reynolds(0.05, -0.2, 1.0e-6)
except fn.InvalidInputError as error:
    print(f"error: {error.name}: {error.reason}")
```

Output:

```text
head loss: 1.283961 m
Reynolds number: 318309.9
error: diameter: must be finite and greater than 0
```

## What you can calculate

All values use SI units.
The [Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) gives the arguments of each function.

- Head loss of a pipe: `hazen_williams_loss`, `hazen_williams_resistance`, `darcy_weisbach_loss`, `manning_loss`, `minor_loss`, `pipe_loss`.
- Friction factor and flow regime: `reynolds`, `darcy_friction_factor`, `colebrook_friction_factor`, `churchill_friction_factor`, `haaland_friction_factor`.
- Demand at a node: `emitter_flow`, `pressure_demand`.
- Pumps: `pump_curve_one_point`, `pump_curve_three_points`, `pump_gain`, `pump_flow_at_head`.
- Tanks: `tank_area`, `tank_volume`, `tank_step`, `tank_fill_time`, `curve_tank_volume`, `curve_tank_level`, `curve_tank_fill_time`, `curve_tank_step`.
- Network solve: `gga_solve` (global gradient method), `ldlt_solve`, `work_len`, `check_slices`.
- Extended-period simulation: `eps_run`, `pattern_factor`.
- Input files: `inp_counts`, `inp_read`, `flow_unit_factor`.
- Version: `__version__` gives the version of the native library.

## Errors and number types

Each numerical function has an `_f32` twin.
A function without a suffix uses double precision.
Both forms return Python `float` values.
An `_f32` value is first rounded in the native single precision calculation.
Scalar arguments are Python `float` values.
Python sequences take the place of arrays, and the functions return values in place of output pointers.

A native failure raises a subclass of `FluidNetworkError`:

| Exception | Cause | Also a subclass of |
|---|---|---|
| `InvalidInputError` | Invalid argument | `ValueError` |
| `NullPointerError` | Null pointer | `ValueError` |
| `ParseError` | Input parse failure | `ValueError` |
| `NoConvergenceError` | Iteration limit | `ArithmeticError` |
| `NoValueError` | Nonfinite result | `ArithmeticError` |
| `SingularError` | Singular network | `ArithmeticError` |
| `PanicError` | Native panic | `RuntimeError` |
| `UnknownErrorError` | Unknown native failure | `RuntimeError` |

Each exception has the fields `status`, `kind`, `kind_name`, `name` (the failing field), `reason` and `position`.
`position` is the zero-based argument position, or `None`.
The fields `expected`, `found`, `index`, `expected_value` and `found_value` are `None` when the native detail does not set them.
`LibraryNotFoundError` is an `OSError`. It occurs when the native library does not load.
After a native failure, the outputs do not change.

## Accuracy

The tests replay the reference fixtures through this package in `f32` and `f64`.
The results have equal bits to the native Rust run.
The [validation report](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/validation-report.json) records the fixture replay of the Rust core.
Its `worst` value is the error divided by `eps * scale + tiny`.
It is not a relative error, a percentage or a physical accuracy bound.
Fixture agreement does not prove accuracy for arbitrary real networks.
The results describe hydraulic behaviour. They do not assess network adequacy.

## Rust core

This package calls the Rust crate [ricemath-fluid-network](https://crates.io/crates/ricemath-fluid-network).
The [source repository](https://github.com/ricemath/ricemath-fluid-network) holds the crate and this package.

## Licence

`MIT OR Apache-2.0`
