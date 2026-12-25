# pyrmathfluidnetwork: notes for Python users

## Number types

A scalar argument is a Python `float`.
A Python `int` also works, and the call converts it to a double.
Each numerical function has an `_f32` twin, for example `reynolds_f32`.
A function without a suffix uses double precision.
Both forms return Python `float` values, but an `_f32` value is first rounded in the native single precision calculation.

```python
import pyrmathfluidnetwork as fn

print(fn.reynolds(0.05, 0.2, 1.0e-6))
print(fn.reynolds(1, 2, 3))
print(fn.reynolds_f32(0.05, 0.2, 1.0e-6))
```

## NaN and infinity

The native library rejects an input that is NaN or infinite.
The call raises `InvalidInputError`.
A result that is not finite raises `NoValueError`.

```python
import math
import pyrmathfluidnetwork as fn

try:
    fn.reynolds(math.nan, 0.2, 1.0e-6)
except fn.InvalidInputError as error:
    print(error)
```

## Wrong argument types

The argument conversion of `ctypes` raises ordinary Python exceptions.
A text value for a number raises `ctypes.ArgumentError`.
A missing argument raises `TypeError`.
These exceptions are not subclasses of `FluidNetworkError`.

```python
import ctypes
import pyrmathfluidnetwork as fn

try:
    fn.reynolds("1", 0.2, 1.0e-6)
except ctypes.ArgumentError as error:
    print(error)
```

## Sequences and buffers

A Python sequence takes the place of a pointer and a length.
The points of a three-point pump curve are a list or a tuple of three `(flow, head)` pairs.
The factors of a pattern are a list, a tuple or an `array.array`.
The functions `ldlt_solve` and `gga_solve` take the buffers `a`, `b`, `work`, `heads` and `flows`.
Pass a `list` of floats for each of these buffers.
The call copies the list to a native array and copies the values back after a successful call.
After a native failure, the list does not change.
The text of the file functions `inp_counts` and `inp_read` is a `str`.

```python
import array
import pyrmathfluidnetwork as fn

print(fn.pump_curve_three_points([(0.0, 60.0), (0.05, 50.0), (0.1, 30.0)]))
print(fn.pattern_factor(array.array("d", [1.0, 2.0]), 3600.0, 5000.0))
```

## Results

A function returns a tuple in place of output pointers.
`hazen_williams_loss` returns `(loss, slope)`.
`pump_curve_one_point` returns three floats.
`gga_solve` returns `Stats(iterations, change)`.
`inp_counts` returns `InpCounts` and `inp_read` returns `InpOptions`.
These records are frozen dataclasses.

```python
import pyrmathfluidnetwork as fn

loss, slope = fn.hazen_williams_loss(0.05, 100.0, 0.2, 130.0)
print(f"{loss:.6f} {slope:.4f}")
```

## Errors

A native failure raises a subclass of `FluidNetworkError`.
Each class also has a base class from Python.
The low byte of the C status gives the class:

| Class | Status | Rust error | Also a |
|---|---:|---|---|
| `InvalidInputError` | 1 | `InvalidInput` | `ValueError` |
| `SingularError` | 2 | `Singular` | `ArithmeticError` |
| `NoConvergenceError` | 3 | `NoConvergence` | `ArithmeticError` |
| `NoValueError` | 4 | `NoValue` | `ArithmeticError` |
| `ParseError` | 5 | `Parse` | `ValueError` |
| `NullPointerError` | 6 | none | `ValueError` |
| `PanicError` | 7 | none | `RuntimeError` |
| `UnknownErrorError` | 8 | any other error | `RuntimeError` |

The exception has the fields `status`, `kind`, `kind_name`, `name` and `reason`.
It also has `position`, `expected`, `found`, `index`, `expected_value` and `found_value`.
`name` is the failing field.
`position` is the zero-based position of the argument, or `None`.
The other fields are `None` when the native detail does not set them.

```python
import pyrmathfluidnetwork as fn

try:
    fn.reynolds(0.05, -0.2, 1.0e-6)
except fn.InvalidInputError as error:
    print(error.status, error.kind_name, error.name, error.position)
    print(error.reason)
    print(isinstance(error, ValueError))
```

`LibraryNotFoundError` is an `OSError`.
It has no native detail fields.

## Keyword arguments and defaults

Each parameter has a name, and you can pass it by keyword.
No function has a default value.
Use `inspect.signature` to see the names.

```python
import inspect
import pyrmathfluidnetwork as fn

print(inspect.signature(fn.hazen_williams_loss))
print(fn.hazen_williams_loss(q=0.05, length=100.0, diameter=0.2, c=130.0))
```

## Callbacks

`gga_solve` takes a Python function `(pipe_index, flow) -> (loss, slope)`.
When the function raises an exception, the call re-raises it after the native call returns.
The model records for `gga_solve`, `eps_run` and `inp_read` are not exports of the package.
They come from the internal `_native.TYPES` mapping.
The test `python/tests/test_replay.py` shows how to build them.

## Threads and the GIL

The C library keeps no state between calls.
Each call has its own detail struct and its own temporary buffers.
`ctypes` releases the GIL during a native call and takes it for a Python callback.
The pyo3 functions also release the GIL while the Rust code runs.
Use separate work and output buffers for each thread.
The test `python/tests/test_threads.py` runs all reference rows serially and then in 8 threads.
It requires equal results.

## The layer in use

The package has two layers: the ctypes layer over the C library and the compiled pyo3 module `_native_pyo3`.
The compiled module binds only a part of the functions.
The package uses the compiled module only when it binds every public function and error class.
Else all functions and error classes come from the ctypes layer.
The module of a function shows the layer in use.

```python
import pyrmathfluidnetwork as fn

print(fn.reynolds.__module__)
print(fn.InvalidInputError.__module__)
```

## Differences from the Rust API

- Each function keeps the order of the arguments of the Rust function.
- A Python sequence takes the place of a slice.
- A returned tuple or record takes the place of an output pointer.
- A Rust `Error` is an exception.
- All values use SI units.

The tests replay the reference fixtures in `f32` and `f64`.
Each result equals the bits of the native Rust run.

## Source package and free-threaded Python

The job `sdist` of `wheels.yml` builds a source package with `maturin sdist`; it holds the Rust sources and no built C library, because the pyo3 module links the C functions and the ctypes layer loads them from the module file as its last step.
The job `freethreaded` builds a wheel for Python 3.14t with `--no-default-features --features free-threaded`, because the abi3 wheels cannot load there.
Both jobs upload artifacts with names that start with `extra-`, so the job `publish` does not take them.
