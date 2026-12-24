# Python

## Install

```sh
pip install pyrmathfluidnetwork
```

The package requires Python 3.11 or newer. Each wheel uses the stable ABI (abi3) of CPython 3.11.
`.github/workflows/wheels.yml` builds wheels for Linux x86_64 and aarch64 (manylinux), macOS x86_64
and arm64, and Windows AMD64. A wheel has no runtime dependency.

To build the wheel from source, build the C library, copy it into the package, and run maturin.
Run these commands from the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-fluid-network-capi
mkdir -p python/pyrmathfluidnetwork/_lib
cp target/release/libricemath_fluid_network_capi.so python/pyrmathfluidnetwork/_lib/
(cd python && maturin build --release --locked -o ../target/wheels)
pip install target/wheels/pyrmathfluidnetwork-*.whl
```

On macOS the library is `libricemath_fluid_network_capi.dylib`. On Windows it is `ricemath_fluid_network_capi.dll`.

## Status

The package `pyrmathfluidnetwork` is in `python/` of the repository.
The wrapper uses the Python standard library only; tests use pytest.
The package reports the native version as `__version__`.

## Wheel

maturin builds the wheel (`python/pyproject.toml`: `bindings = "pyo3"`,
`module-name = "pyrmathfluidnetwork._native_pyo3"`, abi3 for CPython 3.11 and newer). The wheel uses the
compiled pyo3 module `pyrmathfluidnetwork._native_pyo3` and also holds the ctypes layer with the C
library in `pyrmathfluidnetwork/_lib/`. `import pyrmathfluidnetwork` loads the compiled module; the package
functions come from it when it binds every public name, otherwise all of them come from the ctypes
layer, so that the functions and the error classes always come from one layer. `tools/gate.sh`
builds the wheel, installs it in a fresh virtual environment and replays the fixtures through both
layers with equal bits for f64 and f32. `.github/workflows/wheels.yml` builds the same wheel for each
platform with maturin-action; it has no publish step.

Call overhead, ctypes vs pyo3: a ctypes call converts each argument through ctypes objects, binds the
Python signature and checks the C status in Python. A pyo3 call converts the arguments in compiled
code and only builds an exception on failure. For a scalar function such as `reynolds`, the pyo3 call
is expected to take less time than the ctypes call. For network solves the math dominates and the two layers are close.

## Why ctypes

`ctypes` calls the existing C ABI without a Python extension build or another runtime dependency.
The wrapper contains no hydraulic formulas: it marshals inputs, calls the C library and converts
outputs or error details. SI units and the model conventions are those of the Rust API and
[C library](c-api.md). Results describe hydraulic behavior; they do not assess network adequacy.

## Setup

From the repository root, build the shared C library:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-fluid-network-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the source package importable. By default it loads
`target/release/libricemath_fluid_network_capi.so` relative to the repository package.
The extension is `.dylib` on macOS and `.dll` on Windows. Set `RICEMATH_FLUID_NETWORK_LIB`
to select a shared library explicitly; this selects the library, not the Python import path:

```sh
PYTHONPATH=python RICEMATH_FLUID_NETWORK_LIB="$PWD/target/release/libricemath_fluid_network_capi.so" python3 python/examples/example.py
```

An explicit path that cannot be loaded raises `LibraryNotFoundError`; there is no fallback
from an invalid explicit path. A static `.a` archive cannot be loaded by ctypes.

## API

The table lists every name in `__all__`. Each numerical function has an `_f32` twin;
unsuffixed functions use native double precision. Both return Python `float` values, but an
`_f32` value has first been rounded in the native single precision computation.
C names in the table include the complete prefix. Arguments follow the Rust order, with
Python sequences in place of pointer/length pairs and returned values in place of output pointers.
See the [C function table](c-api.md#functions) for arguments and units.

| Python names | C functions | Python result or role |
|---|---|---|
| `emitter_flow`, `emitter_flow_f32` | `rm_fluidnetwork_emitter_flow`, `rm_fluidnetwork_emitter_flow_f32` | tuple[float, float] |
| `pressure_demand`, `pressure_demand_f32` | `rm_fluidnetwork_pressure_demand`, `rm_fluidnetwork_pressure_demand_f32` | tuple[float, float] |
| `reynolds`, `reynolds_f32` | `rm_fluidnetwork_reynolds`, `rm_fluidnetwork_reynolds_f32` | float |
| `darcy_friction_factor`, `darcy_friction_factor_f32` | `rm_fluidnetwork_darcy_friction_factor`, `rm_fluidnetwork_darcy_friction_factor_f32` | float |
| `darcy_weisbach_loss`, `darcy_weisbach_loss_f32` | `rm_fluidnetwork_darcy_weisbach_loss`, `rm_fluidnetwork_darcy_weisbach_loss_f32` | tuple[float, float] |
| `colebrook_friction_factor`, `colebrook_friction_factor_f32` | `rm_fluidnetwork_colebrook_friction_factor`, `rm_fluidnetwork_colebrook_friction_factor_f32` | tuple[float, float] |
| `churchill_friction_factor`, `churchill_friction_factor_f32` | `rm_fluidnetwork_churchill_friction_factor`, `rm_fluidnetwork_churchill_friction_factor_f32` | float |
| `haaland_friction_factor`, `haaland_friction_factor_f32` | `rm_fluidnetwork_haaland_friction_factor`, `rm_fluidnetwork_haaland_friction_factor_f32` | float |
| `hazen_williams_resistance`, `hazen_williams_resistance_f32` | `rm_fluidnetwork_hazen_williams_resistance`, `rm_fluidnetwork_hazen_williams_resistance_f32` | float |
| `hazen_williams_loss`, `hazen_williams_loss_f32` | `rm_fluidnetwork_hazen_williams_loss`, `rm_fluidnetwork_hazen_williams_loss_f32` | tuple[float, float] |
| `work_len`, `work_len_f32` | `rm_fluidnetwork_work_len`, `rm_fluidnetwork_work_len_f32` | int |
| `check_slices`, `check_slices_f32` | `rm_fluidnetwork_check_slices`, `rm_fluidnetwork_check_slices_f32` | None |
| `ldlt_solve`, `ldlt_solve_f32` | `rm_fluidnetwork_ldlt_solve`, `rm_fluidnetwork_ldlt_solve_f32` | None; updates a and b |
| `gga_solve`, `gga_solve_f32` | `rm_fluidnetwork_gga_solve`, `rm_fluidnetwork_gga_solve_f32` | Stats(iterations, change); updates heads, flows and work |
| `inp_counts`, `inp_counts_f32` | `rm_fluidnetwork_inp_counts`, `rm_fluidnetwork_inp_counts_f32` | InpCounts(junctions, reservoirs, tanks, pipes) |
| `inp_read`, `inp_read_f32` | `rm_fluidnetwork_inp_read`, `rm_fluidnetwork_inp_read_f32` | InpOptions(units, headloss); fills tables |
| `flow_unit_factor`, `flow_unit_factor_f32` | `rm_fluidnetwork_flow_unit_factor`, `rm_fluidnetwork_flow_unit_factor_f32` | float |
| `manning_loss`, `manning_loss_f32` | `rm_fluidnetwork_manning_loss`, `rm_fluidnetwork_manning_loss_f32` | tuple[float, float] |
| `minor_loss`, `minor_loss_f32` | `rm_fluidnetwork_minor_loss`, `rm_fluidnetwork_minor_loss_f32` | tuple[float, float] |
| `pipe_loss`, `pipe_loss_f32` | `rm_fluidnetwork_pipe_loss`, `rm_fluidnetwork_pipe_loss_f32` | tuple[float, float] |
| `pump_curve_one_point`, `pump_curve_one_point_f32` | `rm_fluidnetwork_pump_curve_one_point`, `rm_fluidnetwork_pump_curve_one_point_f32` | tuple[float, float, float] |
| `pump_curve_three_points`, `pump_curve_three_points_f32` | `rm_fluidnetwork_pump_curve_three_points`, `rm_fluidnetwork_pump_curve_three_points_f32` | tuple[float, float, float] |
| `pump_gain`, `pump_gain_f32` | `rm_fluidnetwork_pump_gain`, `rm_fluidnetwork_pump_gain_f32` | tuple[float, float] |
| `pump_flow_at_head`, `pump_flow_at_head_f32` | `rm_fluidnetwork_pump_flow_at_head`, `rm_fluidnetwork_pump_flow_at_head_f32` | tuple[float, float] |
| `tank_area`, `tank_area_f32` | `rm_fluidnetwork_tank_area`, `rm_fluidnetwork_tank_area_f32` | float |
| `tank_volume`, `tank_volume_f32` | `rm_fluidnetwork_tank_volume`, `rm_fluidnetwork_tank_volume_f32` | float |
| `tank_step`, `tank_step_f32` | `rm_fluidnetwork_tank_step`, `rm_fluidnetwork_tank_step_f32` | float |
| `pattern_factor`, `pattern_factor_f32` | `rm_fluidnetwork_pattern_factor`, `rm_fluidnetwork_pattern_factor_f32` | float |
| `curve_tank_volume`, `curve_tank_volume_f32` | `rm_fluidnetwork_curve_tank_volume`, `rm_fluidnetwork_curve_tank_volume_f32` | float |
| `curve_tank_level`, `curve_tank_level_f32` | `rm_fluidnetwork_curve_tank_level`, `rm_fluidnetwork_curve_tank_level_f32` | float |
| `tank_fill_time`, `tank_fill_time_f32` | `rm_fluidnetwork_tank_fill_time`, `rm_fluidnetwork_tank_fill_time_f32` | float |
| `curve_tank_fill_time`, `curve_tank_fill_time_f32` | `rm_fluidnetwork_curve_tank_fill_time`, `rm_fluidnetwork_curve_tank_fill_time_f32` | float |
| `curve_tank_step`, `curve_tank_step_f32` | `rm_fluidnetwork_curve_tank_step`, `rm_fluidnetwork_curve_tank_step_f32` | float |
| `eps_run`, `eps_run_f32` | `rm_fluidnetwork_eps_run`, `rm_fluidnetwork_eps_run_f32` | None; updates result buffers |
| `FluidNetworkError` | Native error detail | Base native exception |
| `InvalidInputError` | Native error detail | Invalid argument; also ValueError |
| `LibraryNotFoundError` | Loader | OSError on library load |
| `NoConvergenceError` | Native error detail | Iteration limit; also ArithmeticError |
| `NoValueError` | Native error detail | Nonfinite result; also ArithmeticError |
| `NullPointerError` | Native error detail | Null pointer; also ValueError |
| `PanicError` | Native error detail | Native panic; also RuntimeError |
| `ParseError` | Native error detail | Input parse failure; also ValueError |
| `SingularError` | Native error detail | Singular network; also ArithmeticError |
| `UnknownErrorError` | Native error detail | Unknown native failure; also RuntimeError |
| `__version__` | `rm_fluidnetwork_version` | str; native version |

The result records are frozen dataclasses. Parser options expose integer enums for units and
headloss formula. Model records and typed slices used by network, parser and extended-period calls
currently come from the internal `ricemath_fluid_network._native.TYPES` mapping; they are not
exports in `__all__`. The replay tests demonstrate construction and buffer ownership for these calls.
`gga_solve` accepts a Python callback `(pipe_index, flow) -> (loss, slope)`; an exception from that
callback is re-raised after the native call returns.

Native failures raise a subclass of `FluidNetworkError`. Each exception copies `status` (the complete
C code), `kind`, `kind_name`, `name` (the failing field), `reason`, and `position` (zero-based argument
position, or `None`). The numeric fields `expected`, `found`, `index`, `expected_value` and
`found_value` are `None` unless marked present by the C detail bits. `LibraryNotFoundError` is an
`OSError` from loading, so it has no native detail fields. Python argument binding and ctypes
conversion can also raise ordinary Python exceptions before a native call.
On native failure outputs remain unchanged; list buffers are copied back only after success.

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

## Threads

The C library keeps no state between calls. Each Python invocation allocates its own detail struct
and temporary buffers. ctypes releases the interpreter lock during a native call and acquires it
for Python callbacks. Use separate work and output buffers for each concurrent invocation, including
any model scratch slices and parser tables; do not mutate shared inputs during calls.

`python/tests/test_threads.py` runs all native reference rows serially, then four times through
`ThreadPoolExecutor(max_workers=8)`. It compares every returned value by its bits, and failures by
exception class, status and field name. The test requires completion within 20 seconds.

## Equal bits

The wrapper preserves the native floating-point results. The replay tests compare the complete
reference catalogue in both precisions, including output arrays and error codes, with the native
Rust run. This tests equality with that native build, rather than an approximate decimal comparison.
The Rust core uses libm for transcendental operations. Decimal display rounds the printed value;
use binary packing when checking bit equality.

Run the Python checks from the repository root after building the C library (pytest and ruff
must already be installed; no network access is needed):

```sh
mkdir -p target/python
cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-network-wasm --example fixture_results > target/python/fixture_results.tsv
ruff check --config tools/lint/ruff.toml python/tests/test_threads.py python/tests/test_example.py python/examples/example.py
PYTHONPATH=python RICEMATH_FLUID_NETWORK_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q python/tests
nice -n 10 tools/gate.sh
```

The example test checks the output below against a subprocess run and against the C example's
output block. It also checks that the API table covers exactly `__all__`.

## Example

Run `PYTHONPATH=python python3 python/examples/example.py`. The example imports only the package
and `sys`; it prints successful scalar, pair, curve and single precision calls, followed by a native
input error. Its values are demonstration inputs.

<!-- expected output of python/examples/example.py -->
```text
hazen_williams_loss: code 0 loss 1.28396098299026 slope 47.5541104811207
reynolds: code 0 value 318309.886183791
emitter_flow: code 0 flow 2.23606797749979 slope 0.0559016994374947
pump_curve_one_point: code 0 a 66.6666666666667
reynolds_f32: code 0 value 318310
failed call: code 513 kind 1 name invalid_input position 1
detail: field diameter reason must be finite and greater than 0
```
