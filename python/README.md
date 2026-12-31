# pyrmathfluidnetwork

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This package calculates how water moves in a network of pipes in Python. Think of the water pipes of a town, a factory or a building. It tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. Engineers use it to check a pipe plan before they build it. Developers use it to put these calculations in their own programs. For example, you give it a pipe that is 100 m long and 0.2 m wide, and a flow of 0.05 m^3/s. It tells you how much pressure the water loses in that pipe.

You do not need to know Rust. All values use SI units: head and level in m, flow in m^3/s, time in s.

## Install

```sh
pip install pyrmathfluidnetwork
```

The package needs Python 3.11 or newer. One wheel serves every CPython from 3.11. Wheels exist for these platforms:

- Linux x86_64 and aarch64 (manylinux)
- macOS x86_64 and arm64
- Windows AMD64

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows with CPython 3.11 or newer | wheel (abi3) | on PyPI |
| Other systems that have Rust (for example FreeBSD, riscv64 or ppc64le) | source package | build from the source |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | wheel (free-threaded) | built by the release workflow |

A wheel has no runtime dependency. Use this line to import the package:

```python
import pyrmathfluidnetwork as fn
```

The [install guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python-notes.md) give more. The [Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells how the package works inside.

## Quick start

This program calculates a result:

```python
import pyrmathfluidnetwork as fn

# Head loss of one pipe: flow 0.05 m^3/s, length 100 m, diameter 0.2 m, Hazen-Williams C = 130.
loss, slope = fn.hazen_williams_loss(0.05, 100.0, 0.2, 130.0)
print(f"head loss: {loss:.6f} m")
# Reynolds number: flow 0.05 m^3/s, diameter 0.2 m, kinematic viscosity 1e-6 m^2/s.
print(f"Reynolds number: {fn.reynolds(0.05, 0.2, 1.0e-6):.1f}")
```

Output:

```text
head loss: 1.283961 m
Reynolds number: 318309.9
```

This program shows an error. The diameter is not more than 0, so the call raises an exception:

```python
import pyrmathfluidnetwork as fn

try:
    fn.reynolds(0.05, -0.2, 1.0e-6)
except fn.InvalidInputError as error:
    print(f"error: {error.name}: {error.reason}")
```

Output:

```text
error: diameter: must be finite and greater than 0
```

## Uncertain inputs

A plain call takes plain numbers and does not change. A measured call passes an object that has the attributes `nominal` and `std_dev` in place of a number. Both calls use the same argument order:

```python
import pyrmathfluidnetwork as fn

plain = fn.reynolds(0.05, 0.2, 1.0e-6)
measured = fn.reynolds(0.05, diameter, 1.0e-6)  # diameter has nominal 0.2 and std_dev 0.002
```

| Plain call | Measured call |
|---|---|
| `fn.reynolds(0.05, 0.2, 1.0e-6)` returns a `float`. | `fn.reynolds(0.05, diameter, 1.0e-6)` returns a value of the class of `diameter`. |

- **Order:** a measured input stands at the place of its plain number.
- **Units:** `std_dev` uses the unit of its input. For a temperature, it is a temperature difference.
- **Exact inputs:** a `std_dev` of 0, or a plain number, is an exact input.
- **Shared inputs:** one object used in two calls keeps its correlation, so the difference of two results has the std_dev of the combined derivative.
- **Warnings:** near a corner or an input limit, the call returns the result and issues `NearLimitWarning`. At a point where the native function gives an error, the call raises the error class of the binding with the input name. A `std_dev` that is negative, infinite or NaN raises an error that names `std_dev`.
- **Unavailable outputs:** in a result with more than one field, an output that has no defined value is `None`, and `unavailable` gives the reason.
- Plain calls do not import any uncertainty package.

The guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md) has a worked example, warnings, unavailable outputs and linked inputs.

## Functions

Each function has an `_f32` form (for example `reynolds_f32`). It takes the same arguments and uses single precision. A scalar function without the suffix selects its number type as described above. Floating forms return Python `float` values. Click a name to go to its section.

- Head loss of a pipe: [`hazen_williams_resistance`](#hazen_williams_resistance), [`hazen_williams_loss`](#hazen_williams_loss), [`hazen_williams_loss_rhw`](#hazen_williams_loss_rhw), [`darcy_weisbach_loss`](#darcy_weisbach_loss), [`darcy_weisbach_loss_cw`](#darcy_weisbach_loss_cw), [`manning_loss`](#manning_loss), [`minor_loss`](#minor_loss), [`pipe_loss`](#pipe_loss).
- Friction factor and flow regime: [`reynolds`](#reynolds), [`darcy_friction_factor`](#darcy_friction_factor), [`colebrook_friction_factor`](#colebrook_friction_factor), [`churchill_friction_factor`](#churchill_friction_factor), [`haaland_friction_factor`](#haaland_friction_factor).
- Demand at a node: [`emitter_flow`](#emitter_flow), [`pressure_demand`](#pressure_demand).
- Pumps: [`pump_curve_one_point`](#pump_curve_one_point), [`pump_curve_three_points`](#pump_curve_three_points), [`pump_gain`](#pump_gain), [`pump_flow_at_head`](#pump_flow_at_head).
- Tanks and patterns: [`tank_area`](#tank_area), [`tank_volume`](#tank_volume), [`tank_step`](#tank_step), [`tank_fill_time`](#tank_fill_time), [`curve_tank_volume`](#curve_tank_volume), [`curve_tank_level`](#curve_tank_level), [`curve_tank_fill_time`](#curve_tank_fill_time), [`curve_tank_step`](#curve_tank_step), [`pattern_factor`](#pattern_factor).
- Network solves: [`work_len`](#work_len), [`check_slices`](#check_slices), [`ldlt_solve`](#ldlt_solve), [`sparse_pcg_solve`](#sparse_pcg_solve), [`gga_solve`](#gga_solve), [`eps_run`](#eps_run), [`eps_run_curve_euler`](#eps_run_curve_euler), [`eps_run_curve_trap`](#eps_run_curve_trap).
- Network files: [`inp_counts`](#inp_counts), [`inp_read`](#inp_read), [`flow_unit_factor`](#flow_unit_factor).
- Version: `__version__` is a `str`. It gives the version of the native library.

Words to know: **head** is the energy of the water, written as a height of water in m. **Head loss** is the head that the water loses by friction. **Slope** is how fast a result changes when the input changes. A **record** is an object that holds the data of a pipe, a tank or a network.

Result classes: `Stats` has `iterations` (int) and `change` (float). `InpCounts` has `junctions`, `reservoirs`, `tanks` and `pipes` (all int). `InpOptions` has `units` and `headloss` (both int enums). They are frozen dataclasses.

### `hazen_williams_resistance`

- **In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

- **Call:** `def hazen_williams_resistance(length: float, diameter: float, c: float) -> float`. The form `hazen_williams_resistance_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | float | m | pipe length | finite, more than 0 |
  | `diameter` | float | m | inside diameter | finite, more than 0 |
  | `c` | float | none | Hazen-Williams roughness number | finite, more than 0 |

- **Result:** `float`, resistance `r` (no fixed unit): the loss is `r` times the flow to a power.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when `length`, `diameter` or `c` is not finite or is not more than 0. It also fails when the result is too large for the number type (this can happen in `f32` for a very small pipe). Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  print(f"{fn.hazen_williams_resistance(100.0, 0.2, 130.0):.4f}")
  ```

  Output:

  ```text
  329.5085
  ```
- **Method:** One formula with the Hazen-Williams constant and the pipe size.

### `hazen_williams_loss`

- **In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

- **Call:** `def hazen_williams_loss(q: float, length: float, diameter: float, c: float) -> tuple[float, float]`. The form `hazen_williams_loss_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | float | m^3/s | flow; a negative value means reverse flow | finite |
  | `length` | float | m | pipe length | finite, more than 0 |
  | `diameter` | float | m | inside diameter; not mm | finite, more than 0 |
  | `c` | float | none | Hazen-Williams roughness number | finite, more than 0 |

- **Result:** `tuple[float, float]`: `(h, dh/dq)`. `h` is the head loss in m and has the sign of the flow. `dh/dq` is the slope in m per m^3/s and is never below 0.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when `q` is not finite. It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite in the number type. Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  loss, slope = fn.hazen_williams_loss(0.05, 100.0, 0.2, 130.0)
  print(f"{loss:.6f} {slope:.3f}")
  ```

  Output:

  ```text
  1.283961 47.554
  ```
- **Method:** The Hazen-Williams power law of the flow, with its exact slope.

### `hazen_williams_loss_rhw`

- **In plain words:** Tells you how much head the water loses in a pipe, like `hazen_williams_loss`, with rounded exponents of the Hazen-Williams law.

- **Call:** `def hazen_williams_loss_rhw(q: float, length: float, diameter: float, c: float) -> tuple[float, float]`. The form `hazen_williams_loss_rhw_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | float | m^3/s | flow; a negative value means reverse flow | finite |
  | `length` | float | m | pipe length | finite, more than 0 |
  | `diameter` | float | m | inside diameter; not mm | finite, more than 0 |
  | `c` | float | none | Hazen-Williams roughness number | finite, more than 0 |

- **Result:** `tuple[float, float]`: `(h, dh/dq)`, the head loss in m and its slope in m per m^3/s.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an argument is not finite, or `length`, `diameter` or `c` is not more than 0. Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  loss, slope = fn.hazen_williams_loss_rhw(0.05, 100.0, 0.2, 130.0)
  print(f"{loss:.6f} {slope:.3f}")
  ```

  Output:

  ```text
  1.281202 47.456
  ```
- **Method:** The Hazen-Williams law with rounded exponents, and its slope.

### `darcy_weisbach_loss`

- **In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

- **Call:** `def darcy_weisbach_loss(q: float, length: float, diameter: float, roughness: float, viscosity: float) -> tuple[float, float]`. The form `darcy_weisbach_loss_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | float | m^3/s | flow | finite |
  | `length` | float | m | pipe length | finite, more than 0 |
  | `diameter` | float | m | inside diameter | finite, more than 0 |
  | `roughness` | float | m | wall roughness; not mm | finite, 0 or more |
  | `viscosity` | float | m^2/s | kinematic viscosity | finite, more than 0 |

- **Result:** `tuple[float, float]`: `(h, dh/dq)`, the head loss in m and its slope.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when `q` is not finite. It also fails when `length`, `diameter` or `viscosity` is not finite or is not more than 0, when `roughness` is not finite or is below 0, or when a result is not finite. Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  loss, slope = fn.darcy_weisbach_loss(0.05, 100.0, 0.2, 0.0001, 1.0e-6)
  print(f"{loss:.6f} {slope:.3f}")
  ```

  Output:

  ```text
  1.178715 45.548
  ```
- **Method:** The Darcy-Weisbach formula with the friction factor of `darcy_friction_factor`.

### `darcy_weisbach_loss_cw`

- **In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity. It uses the Colebrook-White law above Reynolds number 4000 and a smooth blend from the laminar law between 2000 and 4000.

- **Call:** `def darcy_weisbach_loss_cw(q: float, length: float, diameter: float, roughness: float, viscosity: float) -> tuple[float, float]`. The form `darcy_weisbach_loss_cw_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | float | m^3/s | flow; a negative value means reverse flow | finite |
  | `length` | float | m | pipe length | finite, more than 0 |
  | `diameter` | float | m | inside diameter; not mm | finite, more than 0 |
  | `roughness` | float | m | wall roughness; not mm | finite, 0 or more |
  | `viscosity` | float | m^2/s | kinematic viscosity | finite, more than 0 |

- **Result:** `tuple[float, float]`: `(h, dh/dq)`, the head loss in m and its slope.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `q` is not finite, `length`, `diameter` or `viscosity` is not more than 0, or `roughness` is below 0. Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  loss, slope = fn.darcy_weisbach_loss_cw(0.05, 100.0, 0.2, 0.0001, 1e-6)
  print(f"{loss:.6f} {slope:.3f}")
  ```

  Output:

  ```text
  1.171049 45.242
  ```
- **Method:** Laminar law, a linear blend, and the Colebrook-White friction factor, with the slope.

### `manning_loss`

- **In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

- **Call:** `def manning_loss(q: float, length: float, diameter: float, n: float) -> tuple[float, float]`. The form `manning_loss_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | float | m^3/s | flow | finite |
  | `length` | float | m | pipe length | finite, more than 0 |
  | `diameter` | float | m | inside diameter | finite, more than 0 |
  | `n` | float | s/m^(1/3) | Manning roughness; not a Hazen-Williams C | finite, more than 0 |

- **Result:** `tuple[float, float]`: `(h, dh/dq)`, the head loss in m and its slope.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when `q` is not finite. It also fails when `length`, `diameter` or `n` is not finite or is not more than 0, or when a result is not finite. Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  loss, slope = fn.manning_loss(0.05, 100.0, 0.2, 0.013)
  print(f"{loss:.6f} {slope:.3f}")
  ```

  Output:

  ```text
  2.323987 92.959
  ```
- **Method:** The Manning formula for a pipe that is full.

### `minor_loss`

- **In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

- **Call:** `def minor_loss(q: float, diameter: float, k: float) -> tuple[float, float]`. The form `minor_loss_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | float | m^3/s | flow | finite |
  | `diameter` | float | m | inside diameter | finite, more than 0 |
  | `k` | float | none | loss coefficient of the fitting; not a length | finite, 0 or more |

- **Result:** `tuple[float, float]`: `(h, dh/dq)`, the head loss in m and its slope.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when `q` is not finite. It also fails when `diameter` is not finite or is not more than 0, when `k` is not finite or is below 0, or when a result is not finite. Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  loss, slope = fn.minor_loss(0.05, 0.2, 1.5)
  print(f"{loss:.6f} {slope:.3f}")
  ```

  Output:

  ```text
  0.193723 7.749
  ```
- **Method:** The loss is `k` times the velocity head of the flow.

### `pipe_loss`

- **In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

- **Call:** `def pipe_loss(law: object, pipe: object, q: float) -> tuple[float, float]`. The form `pipe_loss_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `law` | record | none | the law: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s) or Chezy-Manning | viscosity finite and more than 0 |
  | `pipe` | record | none | pipe data: length, diameter, roughness and minor loss | length, diameter and roughness finite and more than 0; minor loss finite and 0 or more |
  | `q` | float | m^3/s | flow | finite |

- **Result:** `tuple[float, float]`: `(h, dh/dq)`, the head loss in m and its slope.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when the viscosity of the law is not finite or is not more than 0. It also fails when the pipe data are out of range, when `q` is not finite, or when a result is not finite. Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:** This function takes records for the law and the pipe, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** The chosen law gives the main loss. The loss of the fittings is added when `minor_loss` is more than 0.

### `reynolds`

- **In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

- **Call:** `def reynolds(q: float, diameter: float, viscosity: float) -> float`. The form `reynolds_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | float | m^3/s | flow; the sign is ignored | finite |
  | `diameter` | float | m | inside diameter | finite, more than 0 |
  | `viscosity` | float | m^2/s | kinematic viscosity, not dynamic viscosity | finite, more than 0 |

- **Result:** `float`: the Reynolds number, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when `q` is not finite. It also fails when `diameter` or `viscosity` is not finite or is not more than 0, or when the result is not finite. Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  print(f"{fn.reynolds(0.05, 0.2, 1.0e-6):.1f}")
  ```

  Output:

  ```text
  318309.9
  ```
- **Method:** Flow speed times diameter, divided by the viscosity.

### `darcy_friction_factor`

- **In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

- **Call:** `def darcy_friction_factor(re: float, rel_roughness: float) -> float`. The form `darcy_friction_factor_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | float | none | Reynolds number | finite, more than 0 |
  | `rel_roughness` | float | none | wall roughness divided by diameter, not a length | finite, 0 or more |

- **Result:** `float`: the Darcy friction factor, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when `re` is not finite or is not more than 0. It also fails when `rel_roughness` is not finite or is below 0, or when the result is not finite. Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  print(f"{fn.darcy_friction_factor(318309.9, 0.0001):.6f}")
  ```

  Output:

  ```text
  0.015312
  ```
- **Method:** A straight formula for smooth flow, the Swamee-Jain formula for turbulent flow, and a smooth blend between them.

### `colebrook_friction_factor`

- **In plain words:** Gives the friction factor of a pipe wall by the Colebrook equation. Use it when you want a second opinion on `darcy_friction_factor`.

- **Call:** `def colebrook_friction_factor(re: float, rel_roughness: float) -> tuple[float, float]`. The form `colebrook_friction_factor_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | float | none | Reynolds number | finite, more than 0 |
  | `rel_roughness` | float | none | wall roughness divided by diameter | finite, 0 or more |

- **Result:** `tuple[float, float]`: the friction factor and a second value of the solve.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An argument is out of range, not finite or of the wrong size. Correct the argument that `error.name` names.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  print(fn.colebrook_friction_factor(100000.0, 0.0001))
  ```

  Output:

  ```text
  (0.01851386607747165, -3.460217939715009e-08)
  ```
- **Method:** It solves the Colebrook equation by iteration.

### `churchill_friction_factor`

- **In plain words:** Gives the friction factor of a pipe wall by the Churchill formula. It has one formula for smooth and for turbulent flow.

- **Call:** `def churchill_friction_factor(re: float, rel_roughness: float) -> float`. The form `churchill_friction_factor_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | float | none | Reynolds number | finite, more than 0 |
  | `rel_roughness` | float | none | wall roughness divided by diameter | finite, 0 or more |

- **Result:** `float`: the friction factor, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An argument is out of range, not finite or of the wrong size. Correct the argument that `error.name` names.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  print(fn.churchill_friction_factor(100000.0, 0.0001))
  ```

  Output:

  ```text
  0.01846262456628006
  ```
- **Method:** The Churchill formula.

### `haaland_friction_factor`

- **In plain words:** Gives the friction factor of a pipe wall by the Haaland formula. It is a short formula for turbulent flow.

- **Call:** `def haaland_friction_factor(re: float, rel_roughness: float) -> float`. The form `haaland_friction_factor_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | float | none | Reynolds number | finite, more than 0 |
  | `rel_roughness` | float | none | wall roughness divided by diameter | finite, 0 or more |

- **Result:** `float`: the friction factor, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An argument is out of range, not finite or of the wrong size. Correct the argument that `error.name` names.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  print(fn.haaland_friction_factor(100000.0, 0.0001))
  ```

  Output:

  ```text
  0.018265053014793857
  ```
- **Method:** The Haaland formula.

### `emitter_flow`

- **In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

- **Call:** `def emitter_flow(coefficient: float, exponent: float, pressure: float) -> tuple[float, float]`. The form `emitter_flow_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coefficient` | float | m^3/s at 1 m | flow at 1 m of pressure head | finite, 0 or more |
  | `exponent` | float | none | power of the pressure | finite, more than 0 |
  | `pressure` | float | m | pressure head; not Pa | finite |

- **Result:** `tuple[float, float]`: `(q, dq/dp)`, the flow in m^3/s and its slope. A pressure of 0 or less gives `(0.0, 0.0)`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when `coefficient` is not finite or is below 0. It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite. Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  flow, slope = fn.emitter_flow(0.001, 0.5, 25.0)
  print(f"{flow:.6f} {slope:.6f}")
  ```

  Output:

  ```text
  0.005000 0.000100
  ```
- **Method:** A power law of the pressure head.

### `pressure_demand`

- **In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

- **Call:** `def pressure_demand(required: float, p_min: float, p_required: float, pressure: float, exponent: float) -> tuple[float, float]`. The form `pressure_demand_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `required` | float | m^3/s | full demand | finite, 0 or more |
  | `p_min` | float | m | pressure head at or below which the flow is 0 | finite |
  | `p_required` | float | m | pressure head at or above which the flow is the full demand | finite, more than `p_min` |
  | `pressure` | float | m | the pressure head (fourth argument) | finite |
  | `exponent` | float | none | power for the range between the limits | finite, more than 0 |

- **Result:** `tuple[float, float]`: `(q, dq/dp)`, the flow in m^3/s and its slope.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when `required` is not finite or is below 0. It also fails when a pressure is not finite, when `p_required` is not more than `p_min`, when `exponent` is not finite or is not more than 0, or when a result is not finite. Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  flow, slope = fn.pressure_demand(0.01, 0.0, 20.0, 10.0, 0.5)
  print(f"{flow:.6f} {slope:.6f}")
  ```

  Output:

  ```text
  0.007071 0.000354
  ```
- **Method:** Between the two limits the flow is the full demand times a power of the share of the pressure range.

### `pump_curve_one_point`

- **In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

- **Call:** `def pump_curve_one_point(flow: float, head: float) -> tuple[float, float, float]`. The form `pump_curve_one_point_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `flow` | float | m^3/s | design flow | finite, more than 0 |
  | `head` | float | m | design head | finite, more than 0 |

- **Result:** `tuple[float, float, float]`: the curve `(h0, r, c)`. `h0` is the head at no flow in m. `r` is a drop factor. `c` is an exponent (always 2).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when `flow` or `head` is not finite or is not more than 0. It also fails when a result is not finite. Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  print(fn.pump_curve_one_point(0.05, 30.0))
  ```

  Output:

  ```text
  (40.0, 4000.0, 2.0)
  ```
- **Method:** The head at no flow is 4/3 of the design head. The head falls to 0 at twice the design flow.

### `pump_curve_three_points`

- **In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

- **Call:** `def pump_curve_three_points(points: Sequence[Sequence[float]]) -> tuple[float, float, float]`. The form `pump_curve_three_points_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | Sequence[Sequence[float]] | m^3/s and m | three `[flow, head]` pairs | all finite; first flow 0; flows rise; heads fall (last head 0 or more) |

- **Result:** `tuple[float, float, float]`: the curve `(h0, r, c)`: the head at no flow in m, a drop factor and an exponent.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when a value is not finite, the first flow is not 0, the flows do not rise, or the heads do not fall. It also fails when `r` or `c` is not finite. Correct the argument that `error.name` names.
- **Example:** This function takes a table of pairs of numbers that must be a C array of doubles, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** It solves for the drop factor and the exponent so that the curve goes through the three points.

### `pump_gain`

- **In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

- **Call:** `def pump_gain(curve: Sequence[float], speed: float, q: float) -> tuple[float, float]`. The form `pump_gain_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | Sequence[float] | m and others | `(h0, r, c)` from a curve function | finite; `h0` more than 0, `r` 0 or more, `c` more than 0 |
  | `speed` | float | none | speed as a ratio of full speed (1 is full speed); not rpm | finite, more than 0 |
  | `q` | float | m^3/s | flow | finite, 0 or more |

- **Result:** `tuple[float, float]`: `(h, dh/dq)`, the head gain in m and its slope (never above 0).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when `curve`, `speed` or `q` is out of range. It also fails when a result is not finite (the slope at no flow when `c` is below 1). Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  curve = fn.pump_curve_one_point(0.05, 30.0)
  gain, slope = fn.pump_gain(curve, 1.0, 0.03)
  print(f"{gain:.3f} {slope:.3f}")
  ```

  Output:

  ```text
  36.400 -240.000
  ```
- **Method:** The curve at full speed, scaled with the pump affinity laws.

### `pump_flow_at_head`

- **In plain words:** Tells you the flow of a pump at a given head and speed. It is the reverse of `pump_gain`.

- **Call:** `def pump_flow_at_head(curve: Sequence[float], speed: float, head: float) -> tuple[float, float]`. The form `pump_flow_at_head_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | Sequence[float] | m and others | `(h0, r, c)` from a curve function | as for `pump_gain` |
  | `speed` | float | none | ratio of full speed | finite, more than 0 |
  | `head` | float | m | head that the pump must give | finite |

- **Result:** `tuple[float, float]`: the flow in m^3/s that gives this head, and a slope.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An argument is out of range, not finite or of the wrong size. Correct the argument that `error.name` names.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  curve = fn.pump_curve_one_point(0.05, 30.0)
  flow, slope = fn.pump_flow_at_head(curve, 1.0, 20.0)
  print(f"{flow:.6f} {slope:.6f}")
  ```

  Output:

  ```text
  0.070711 -0.001768
  ```
- **Method:** It inverts the pump curve of `pump_gain`.

### `tank_area`

- **In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

- **Call:** `def tank_area(tank: object) -> float`. The form `tank_area_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tank` | record | none | tank data: elevation, levels and diameter | levels finite with 0 <= min_level <= init_level <= max_level; diameter finite, more than 0 |

- **Result:** `float`: the area in m^2.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when a field of the tank is out of range. It also fails when the area is not finite. Correct the argument that `error.name` names.
- **Example:** This function takes a tank record, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** Pi times the diameter squared, divided by 4.

### `tank_volume`

- **In plain words:** Tells you how much water a round tank holds at a given level.

- **Call:** `def tank_volume(tank: object, level: float) -> float`. The form `tank_volume_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tank` | record | none | tank data: elevation, levels and diameter | levels finite with 0 <= min_level <= init_level <= max_level; diameter finite, more than 0 |
  | `level` | float | m | water depth above the tank bottom | finite, from `min_level` to `max_level` |

- **Result:** `float`: the volume in m^3.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when a field of the tank is out of range. It also fails when `level` is not finite or is outside the limits, or when the volume is not finite. Correct the argument that `error.name` names.
- **Example:** This function takes a tank record, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** The area times the level.

### `tank_step`

- **In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

- **Call:** `def tank_step(tank: object, level: float, inflow: float, dt: float) -> float`. The form `tank_step_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tank` | record | none | tank data: elevation, levels and diameter | levels finite with 0 <= min_level <= init_level <= max_level; diameter finite, more than 0 |
  | `level` | float | m | present depth | finite, from `min_level` to `max_level` |
  | `inflow` | float | m^3/s | net flow into the tank; negative drains | finite |
  | `dt` | float | s | time step | finite, more than 0 |

- **Result:** `float`: the new level in m, between `min_level` and `max_level`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when a field of the tank is out of range or `level` is out of range. It also fails when `inflow` is not finite, when `dt` is not finite or is not more than 0, or when the level is not finite. Correct the argument that `error.name` names.
- **Example:** This function takes a tank record, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** The level changes by the inflow times `dt`, divided by the area. Then the level is cut to the limits.

### `tank_fill_time`

- **In plain words:** Tells you how long a round tank needs to reach a limit level at a given inflow.

- **Call:** `def tank_fill_time(tank: object, level: float, inflow: float) -> float`. The form `tank_fill_time_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tank` | record | none | tank data: elevation, levels and diameter | levels finite with 0 <= min_level <= init_level <= max_level; diameter finite, more than 0 |
  | `level` | float | m | present depth | finite, from `min_level` to `max_level` |
  | `inflow` | float | m^3/s | net flow into the tank | finite |

- **Result:** `float`: the time in s.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An argument is out of range, not finite or of the wrong size. Correct the argument that `error.name` names.
- **Example:** This function takes a tank record, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** The volume to move divided by the inflow.

### `curve_tank_volume`

- **In plain words:** Tells you the volume of a tank with a given depth curve at a given level.

- **Call:** `def curve_tank_volume(curve: Sequence[Sequence[float]], level: float) -> float`. The form `curve_tank_volume_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | Sequence[Sequence[float]] | m and m^3 | the tank curve, pairs of level and volume | valid curve |
  | `level` | float | m | water depth | inside the curve |

- **Result:** `float`: the volume in m^3.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An argument is out of range, not finite or of the wrong size. Correct the argument that `error.name` names.
- **Example:** This function takes a curve as a C array, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** It reads the volume from the curve.

### `curve_tank_level`

- **In plain words:** Tells you the level of a tank with a given depth curve at a given volume.

- **Call:** `def curve_tank_level(curve: Sequence[Sequence[float]], volume: float) -> float`. The form `curve_tank_level_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | Sequence[Sequence[float]] | m and m^3 | the tank curve, pairs of level and volume | valid curve |
  | `volume` | float | m^3 | water volume | inside the curve |

- **Result:** `float`: the level in m.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An argument is out of range, not finite or of the wrong size. Correct the argument that `error.name` names.
- **Example:** This function takes a curve as a C array, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** It reads the level from the curve.

### `curve_tank_fill_time`

- **In plain words:** Tells you how long a tank with a depth curve needs to reach a limit level at a given inflow.

- **Call:** `def curve_tank_fill_time(curve: Sequence[Sequence[float]], level: float, inflow: float) -> float`. The form `curve_tank_fill_time_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | Sequence[Sequence[float]] | m and m^3 | the tank curve, pairs of level and volume | valid curve |
  | `level` | float | m | present depth | inside the curve |
  | `inflow` | float | m^3/s | net flow into the tank | finite |

- **Result:** `float`: the time in s.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An argument is out of range, not finite or of the wrong size. Correct the argument that `error.name` names.
- **Example:** This function takes a curve as a C array, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** The volume to move divided by the inflow.

### `curve_tank_step`

- **In plain words:** Gives the new level of a tank with a depth curve after a time step.

- **Call:** `def curve_tank_step(curve: Sequence[Sequence[float]], level: float, inflow: float, dt: float) -> float`. The form `curve_tank_step_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curve` | Sequence[Sequence[float]] | m and m^3 | the tank curve, pairs of level and volume | valid curve |
  | `level` | float | m | present depth | inside the curve |
  | `inflow` | float | m^3/s | net flow into the tank | finite |
  | `dt` | float | s | time step | finite, more than 0 |

- **Result:** `float`: the new level in m.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An argument is out of range, not finite or of the wrong size. Correct the argument that `error.name` names.
- **Example:** This function takes a curve as a C array, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** It adds the volume of the inflow and reads the level from the curve.

### `pattern_factor`

- **In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

- **Call:** `def pattern_factor(factors: Sequence[float], step: float, time: float) -> float`. The form `pattern_factor_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `factors` | Sequence[float] | none | the pattern | one or more values, each finite and 0 or more |
  | `step` | float | s | time that one value lasts | finite, more than 0 |
  | `time` | float | s | the time | finite, 0 or more |

- **Result:** `float`: the multiplier, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when `factors` is empty or holds a bad value. It also fails when `step` is not finite or is not more than 0, when `time` is not finite or is below 0, or when the result is not finite. Correct the argument that `error.name` names.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  print(fn.pattern_factor([0.8, 1.0, 1.2], 3600.0, 5000.0))
  ```

  Output:

  ```text
  1.0
  ```
- **Method:** It counts how many steps have passed and takes that value of the list. The list starts again at its end.

### `work_len`

- **In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

- **Call:** `def work_len(junctions: int, pipes: int) -> int`. The form `work_len_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `junctions` | int | count | number of junctions | 0 or more |
  | `pipes` | int | count | number of pipes | 0 or more |

- **Result:** `int`: the length of the work buffer, as a count of values.
- **Errors:**
  - This function raises no error from the library. It does not check the counts.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  print(fn.work_len(3, 4))
  ```

  Output:

  ```text
  20
  ```
- **Method:** The number of junctions squared, plus the number of junctions, plus two times the number of pipes.

### `check_slices`

- **In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

- **Call:** `def check_slices(net: object, work: list[float], heads: list[float], flows: list[float]) -> None`. The form `check_slices_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | record | none | the network (only the counts are used) | valid |
  | `work` | list[float] | none | work buffer | at least `work_len` values |
  | `heads` | list[float] | none | one value for each junction | exact length |
  | `flows` | list[float] | none | one value for each pipe | exact length |

- **Result:** `None`, when all sizes are right.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when `work` is shorter than `work_len`, `heads` does not have one value for each junction, or `flows` does not have one value for each pipe. It checks them in this order. Correct the argument that `error.name` names.
- **Example:** This function takes network records, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** It compares the lengths of the buffers with the counts of the network.

### `ldlt_solve`

- **In plain words:** Solves a set of linear equations with a symmetric matrix. `gga_solve` uses this kind of step inside.

- **Call:** `def ldlt_solve(a: list[float], b: list[float]) -> None`. The form `ldlt_solve_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | list[float] | none | matrix values; the list is changed in place | finite |
  | `b` | list[float] | none | right side; the list holds the solution after the call | finite |

- **Result:** `None`. The lists `a` and `b` are changed in place after a successful call.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An argument is out of range, not finite or of the wrong size. Correct the argument that `error.name` names.
  - `SingularError` (also `ArithmeticError`): the solve or the file fails for this function. Read `error.reason`, then correct the data.
- **Example:** This function takes arrays of C doubles, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** An LDL^T factorisation.

### `sparse_pcg_solve`

- **In plain words:** Solves a sparse system A x = b, where A is symmetric positive definite and stored by rows (CSR). The answer goes into the list `x`; `work` is scratch space.

- **Call:** `def sparse_pcg_solve(row_ptr: Sequence[int], col: Sequence[int], val: Sequence[float], b: Sequence[float], x: list[float], work: list[float], tol: float, max_iter: int) -> int`. The form `sparse_pcg_solve_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `row_ptr` | list[int] | none | start of each row in `col` and `val`, plus the end | length n + 1 |
  | `col` | list[int] | none | column of each value | same length as `val` |
  | `val` | list[float] | none | values of A | finite |
  | `b` | list[float] | none | right side | length n |
  | `x` | list[float] | none | start guess; replaced by the solution | length n |
  | `work` | list[float] | none | scratch space | length 4 n or more |
  | `tol` | float | none | stop tolerance | finite, more than 0 |
  | `max_iter` | int | none | largest number of steps | 1 or more |

- **Result:** `int`: the number of steps taken.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a list has a wrong length or an argument is out of range. Correct the argument that `error.name` names.
  - `NoConvergenceError` (also `ArithmeticError`): the tolerance was not reached in `max_iter` steps. `x` and `work` may have changed.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  x, work = [0.0] * 3, [0.0] * 12
  steps = fn.sparse_pcg_solve(
      [0, 2, 5, 7], [0, 1, 0, 1, 2, 1, 2],
      [4.0, 1.0, 1.0, 3.0, 1.0, 1.0, 2.0], [1.0, 2.0, 3.0],
      x, work, 1e-10, 50,
  )
  print(steps, " ".join(f"{v:.6f}" for v in x))
  ```

  Output:

  ```text
  3 0.222222 0.111111 1.444444
  ```
- **Method:** Conjugate gradient with a Jacobi (diagonal) preconditioner.

### `gga_solve`

- **In plain words:** Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known.

- **Call:** `def gga_solve(net: object, loss: Callable[[int, float], tuple[float, float]], options: object, work: list[float], heads: list[float], flows: list[float]) -> Stats`. The form `gga_solve_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `net` | record | m, m^3/s | junctions, fixed-head nodes and pipes | all finite; pipe data valid |
  | `loss` | Callable | m | function `(pipe_index, flow) -> (h, dh/dq)` | an exception in it is raised again after the call |
  | `options` | record | none | `tolerance` and `max_iterations` | tolerance finite, more than 0; iterations 1 or more |
  | `work` | list[float] | none | work buffer that you own | at least `work_len(junctions, pipes)` values |
  | `heads` | list[float] | m | output: one value for each junction | exact length |
  | `flows` | list[float] | m^3/s | output: one value for each pipe | exact length |

- **Result:** `Stats`, a frozen dataclass with `iterations` (int, the rounds used) and `change` (float, the last change). The lists `heads` and `flows` hold the heads in m and the flows in m^3/s after a successful call.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when the network, the options or the buffer sizes are not valid. It also fails when a junction has no path of open pipes to a fixed-head node, when the solve does not settle within `max_iterations`, when a result is not finite, or when `loss` fails. Correct the argument that `error.name` names.
  - `SingularError` (also `ArithmeticError`): the solve or the file fails for this function. Read `error.reason`, then correct the data.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use values in a normal range.
- **Example:** This function takes network and option records, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** The global gradient method: it guesses the flows and improves them in rounds until the change is small.

### `eps_run`

- **In plain words:** Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling.

- **Call:** `def eps_run(model: object, options: object, buffers: object, results: object) -> None`. The form `eps_run_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `model` | record | s, m, m^3/s | network, tanks, demand pattern and steps | `hydraulic_step` and `pattern_step` finite, more than 0; `steps` 1 or more; pattern not empty |
  | `options` | record | none | as for `gga_solve` | as for `gga_solve` |
  | `buffers` | record | none | work buffers that you own | sizes as the record says |
  | `results` | record | m, m^3/s | output arrays for heads, flows and tank levels | sizes as the record says |

- **Result:** `None`. The arrays in `results` hold the heads, flows and tank levels of every step after a successful call.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when a tank, the network, the pattern, a step, `steps`, the options or a buffer length is not valid. It also fails when the solve of a step fails, or when a time, demand, tank head or inflow is not finite. After an error the arrays hold partial values. Correct the argument that `error.name` names.
  - `NoConvergenceError` (also `ArithmeticError`): the solve or the file fails for this function. Read `error.reason`, then correct the data.
- **Example:** This function takes model and buffer records, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** For each step it sets the demands from the pattern, solves the network with `gga_solve`, and moves each tank with the rule of `tank_step`.

### `eps_run_curve_euler`

- **In plain words:** Runs a network through time like `eps_run`, but each tank can have a table of level and volume. The level moves with the explicit Euler level step.

- **Call:** `def eps_run_curve_euler(model: object, curves: object, options: object, buffers: object, results: object) -> None`. The form `eps_run_curve_euler_f32` uses single precision.
- **Inputs:** As for `eps_run`, and `curves`: a record `EpsCurves(counts, values)` with one point count for each tank (0 for a round tank) and the `level, volume` pairs of all tanks in tank order.
- **Result:** `None`. The arrays in `results` hold the heads, flows and tank levels of every step after a successful call.
- **Errors:** `InvalidInputError` when `curves` does not match the tanks or does not cover their level limits, and the errors of `eps_run`.

### `eps_run_curve_trap`

- **In plain words:** Runs a network through time like `eps_run`, but each tank can have a table of level and volume. The level moves with the trapezoidal level step.

- **Call:** `def eps_run_curve_trap(model: object, curves: object, options: object, buffers: object, results: object) -> None`. The form `eps_run_curve_trap_f32` uses single precision.
- **Inputs:** As for `eps_run`, and `curves`: a record `EpsCurves(counts, values)` with one point count for each tank (0 for a round tank) and the `level, volume` pairs of all tanks in tank order.
- **Result:** `None`. The arrays in `results` hold the heads, flows and tank levels of every step after a successful call.
- **Errors:** `InvalidInputError` when `curves` does not match the tanks or does not cover their level limits, and the errors of `eps_run`.

### `inp_counts`

- **In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

- **Call:** `def inp_counts(text: str) -> InpCounts`. The form `inp_counts_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | str | none | the file content as text; not a path | section headers valid |

- **Result:** `InpCounts`, a frozen dataclass with the integer fields `junctions`, `reservoirs`, `tanks` and `pipes`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when a section header is bad, or a data line comes before any section. It does not check the numbers. Correct the argument that `error.name` names.
  - `ParseError` (also `ValueError`): the solve or the file fails for this function. Read `error.reason`, then correct the data.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  print(
      fn.inp_counts(
          "[JUNCTIONS]\nJ1 10\n[RESERVOIRS]\nR1 50\n[PIPES]\nP1 R1 J1 100 200 130 0 Open\n"
      )
  )
  ```

  Output:

  ```text
  InpCounts(junctions=1, reservoirs=1, tanks=0, pipes=1)
  ```
- **Method:** It scans the lines of the core sections and counts the data lines.

### `inp_read`

- **In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

- **Call:** `def inp_read(text: str, tables: object) -> InpOptions`. The form `inp_read_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | str | none | the file content as text | format valid; every number finite |
  | `tables` | record | none | buffers that you own, sized with `inp_counts` | exact lengths |

- **Result:** `InpOptions`, a frozen dataclass with `units` (flow unit, integer enum) and `headloss` (loss formula, integer enum). The buffers in `tables` hold the ids, junctions, reservoirs, tanks and pipes. The numbers are not converted. The default flow unit is gallons per minute.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The function fails when a buffer has the wrong length, or the file has a format error. After an error the buffers can hold partial values. Correct the argument that `error.name` names.
  - `ParseError` (also `ValueError`): the solve or the file fails for this function. Read `error.reason`, then correct the data.
- **Example:** This function takes buffers, which the package does not export, so the page shows no call. [The Python guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/python.md) tells where the tests build them.
- **Method:** It reads the lines of each section in turn and fills the buffers.

### `flow_unit_factor`

- **In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

- **Call:** `def flow_unit_factor(units: int) -> float`. The form `flow_unit_factor_f32` uses single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `units` | int | none | the flow unit that `inp_read` returned (`InpOptions.units`) | a valid unit code from 0 to 9 |

- **Result:** `float`: the factor. Multiply a flow in the file unit by it to get m^3/s.
- **Errors:**
  - This function raises no error from the library.
- **Example:**

  ```python
  import pyrmathfluidnetwork as fn

  print(fn.flow_unit_factor(1))
  ```

  Output:

  ```text
  6.30901964e-05
  ```
- **Method:** A fixed table of exact unit definitions.

## Errors

A failed call raises a subclass of `FluidNetworkError`. Each subclass is also a Python built-in error, so `except ValueError` works too.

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

```python
import pyrmathfluidnetwork as fn

try:
    fn.hazen_williams_loss(0.05, 100.0, 0.2, -130.0)
except fn.InvalidInputError as error:
    print("name:", error.name)
    print("reason:", error.reason)
    print("position:", error.position)
    print("kind_name:", error.kind_name)
    print("is ValueError:", isinstance(error, ValueError))
```

Output:

```text
name: c
reason: must be finite and greater than 0
position: 3
kind_name: invalid_input
is ValueError: True
```

Each exception has these attributes: `status`, `kind`, `kind_name`, `name` (the failing argument), `reason` and `position` (the zero-based argument position, or `None`). The attributes `expected`, `found`, `index`, `expected_value` and `found_value` are `None` when the library gives no value. `LibraryNotFoundError` is an `OSError`. It occurs when the native library does not load. After a failed call, the output buffers do not change.

## Number types

- Scalar arguments and results are Python `float` values. Counts are `int`.
- A function without a suffix uses double precision (`f64`).
- An `_f32` function rounds in single precision (`f32`) and returns the value as a Python `float`.
- Python sequences take the place of arrays. The functions return values in place of output pointers.

## Accuracy

Tests compare the results of this package with the results of the Rust library, for `f32` and `f64`. The bits of the results are equal. The Rust library was compared with independent reference calculations. The [validation report](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/validation-report.json) gives the result of each function. The largest value in it is 2.279e+03, for `gga_solve` in `f64`. This value is the error divided by `eps * scale + tiny`. It is not a relative error, a percentage or a physical accuracy bound. Agreement with the reference data does not prove accuracy for every real network. The results describe hydraulic behaviour. They do not say if a network is adequate.

The batch functions are in the Rust library only.
Not in this language: batch_kernel, force_scalar_kernel, reynolds_batch, minor_loss_batch

## Release notes

The newest release is first. [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/CHANGELOG.md) has the full list.

- **0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1 (2026-12-11):** First release of `pyrmathfluidnetwork` on PyPI. It has the same functions as the Rust library, is safe to use from threads, and has a checked example.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-network/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Number types

For scalar calls, Python selects the form from the real arguments. All `float`
arguments use the same double-precision calculation and return the same bits as
before. For example, `pump_curve_one_point(1.0, 3.0)` returns `(4.0, 1.0, 2.0)`.

All integer or `fractions.Fraction` arguments select the ratio form. For example,
`pump_curve_one_point(1, 3)` and
`pump_curve_one_point(Fraction(1, 1), Fraction(3, 1))` both return
`(Fraction(4, 1), Fraction(1, 1), Fraction(2, 1))` after
`from fractions import Fraction`. You can also call the explicit `_ratio` or
`_i64` name. `_i64` accepts integers only.

The formulas in this release have rounded ratio forms. Their Fraction results
hold the exact bits of the rounded double result, rather than an exact solution
of the hydraulic formula. Python can hold that Fraction even when the C output
pair is too small. Large input pairs also use the checked plain calculation.
The explicit `_i64` form takes signed 64-bit integers. A zero denominator is an
error; Fraction itself refuses to create one.
An integer such as `2**53 + 1` that double precision cannot hold exactly is an
error. When a float appears beside an integer or Fraction, the plain form is
used after checking integers for exact representation. A bool is refused.

After `import numpy as np`, all `np.float32` arguments select single precision:
`pump_curve_one_point(np.float32(1), np.float32(3))` returns
`(4.0, 1.0, 2.0)`. The existing `pump_curve_one_point_f32(1.0, 3.0)` has the
same output without NumPy. Importing this package does not import NumPy.
Values outside the finite f32 range are errors. Results remain Python floats.

<!-- number-forms:start -->

Forms unavailable through this binding:

| Functions | Missing forms | Reason |
| --- | --- | --- |
| `reynolds_batch` | f64 | The present Python binding has no export for this function. |
| `minor_loss_batch` | f64 | The present Python binding has no export for this function. |
| `pipe_loss` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `pump_gain` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `pump_flow_at_head` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `node_mix` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `tank_fifo_outflow` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `tank_lifo_outflow` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `tank_volume` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `tank_step` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `pattern_factor` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `curve_tank_volume` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `curve_tank_level` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `tank_fill_time` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `curve_tank_fill_time` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `curve_tank_step` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `tank_event_time_lin` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `curve_tank_event_time_lin` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |
| `event_step` | ratio, integer | The C ABI has no scalar ratio export for this list, array or record. |

A dash in the manifest means that the form is not defined. Existing `_f32` names
for records and buffers remain available; these require caller-owned C storage.

<!-- number-forms:end -->
