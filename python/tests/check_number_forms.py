# Copyright (c) 2026 Kevin J. Rice
"""Executable checks invoked by the Rust integration harness."""

import ctypes as ct
import importlib
import inspect
import runpy
import struct
import sys
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path
from types import ModuleType
from typing import Self

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "python"))
api = importlib.import_module("pyrmathfluidnetwork")
forms = importlib.import_module("pyrmathfluidnetwork._number_forms_data").FORMS
native = importlib.import_module("pyrmathfluidnetwork._native")
runtime = importlib.import_module("pyrmathfluidnetwork._number_forms")


def values(result: float | Fraction | tuple[float | Fraction, ...]) -> tuple[float | Fraction, ...]:
    """Normalize the scalar or tuple return shape."""
    return result if isinstance(result, tuple) else (result,)


def bits(result: float | Fraction | tuple[float | Fraction, ...]) -> tuple[bytes, ...]:
    """Retain signed zero and every f64 bit."""
    return tuple(struct.pack("d", v) for v in values(result))


def rejects(call: Callable[..., object], *args: object) -> None:
    """Require invalid numbers to raise without returning a numeric result."""
    try:
        call(*args)
    except (ValueError, TypeError, ArithmeticError, api.FluidNetworkError):
        return
    message = f"accepted invalid argument: {call.__name__}"
    raise AssertionError(message)


def coverage() -> None:
    """Given each manifest form, require its export or the page's explanation."""
    generator = runpy.run_path(str(ROOT / "tools/gen_capi_forms.py"))
    rows = generator["table"](ROOT)
    page = (ROOT / "python/README.md").read_text()
    assert page.splitlines().count("## Number types") == 1, "keep one Number types section"
    for row in rows:
        name = row["function"]
        for form, suffix in (("f64", ""), ("f32", "_f32"),
                             ("ratio", "_ratio"), ("integer", "_i64")):
            if row[form] != "-":
                assert hasattr(api, name + suffix) or (
                    f"| `{name}` |" in page
                    and form in page.split(f"| `{name}` |")[1].split("\n")[0]
                ), (name, form)
    assert "numpy" not in sys.modules, "importing the package loaded numpy"


def examples() -> None:
    """Given each scalar example, check plain bits, fractions and explicit forms."""
    for name, (parameters, count, example) in forms.items():
        plain = getattr(api, name)
        for suffix in ("", "_ratio", "_i64", "_f32"):
            call = getattr(api, name + suffix)
            assert name + suffix in api.__all__, (name, suffix)
            assert tuple(inspect.signature(call).parameters) == parameters, (name, suffix)
        expected = plain(*example)
        assert bits(expected) == bits(plain.__wrapped__(*example)), name
        assert bits(plain(**dict(zip(parameters, example, strict=True)))) == bits(expected), name
        ratios = [Fraction(str(v)) for v in example]
        exact = getattr(api, name + "_ratio")(*ratios)
        assert all(isinstance(v, Fraction) for v in values(exact)), name
        assert bits(tuple(map(float, values(exact)))) == bits(expected), name
        assert plain(*ratios) == exact, name
        # Preserve each example's value while exercising an integer input.
        mixed = list(example)
        index = next((i for i, v in enumerate(example) if v.is_integer()), None)
        if index is not None:
            mixed[index] = int(mixed[index])
            assert bits(plain(*mixed)) == bits(expected), name
        single = getattr(api, name + "_f32")
        assert bits(single(*example)) == bits(single.__wrapped__(*example)), name
        integers = [int(v) for v in example]
        try:
            integer = getattr(api, name + "_i64")(*integers)
        except api.FluidNetworkError as error:
            try:
                plain.__wrapped__(*map(float, integers))
            except api.FluidNetworkError:
                pass
            else:
                message = f"integer example failed: {name}"
                raise AssertionError(message) from error
        else:
            assert integer == getattr(api, name + "_ratio")(*integers), name
        for suffix in ("", "_ratio", "_i64", "_f32"):
            call = getattr(api, name + suffix)
            invalid: list[object] = list(ratios if suffix == "_ratio" else example)
            invalid[0] = True
            rejects(call, *invalid)
        for suffix in ("", "_ratio", "_i64"):
            invalid = list(ratios if suffix else example)
            invalid[0] = 2**53 + 1
            rejects(getattr(api, name + suffix), *invalid)
        overflow = list(example)
        overflow[0] = 1e39
        rejects(single, *overflow)
        assert len(values(expected)) == count


def edges() -> None:
    """Given edge inputs, reject invalid ratios and preserve f32 selection."""
    rejects(Fraction, 1, 0)
    native_ratio = native.LIB.rm_fluidnetwork_reynolds_ratio
    output = runtime.Ratio(7, 9)
    detail = native.TYPES["FluidnetworkErrorDetail"]()
    status = native_ratio(runtime.Ratio(1, 0), runtime.Ratio(1, 1), runtime.Ratio(1, 1),
                          ct.byref(output), ct.byref(detail))
    assert status != 0
    assert (output.num, output.den) == (7, 9)
    rejects(api.reynolds, 2**53 + 1, 1.0, 1.0)
    rejects(api.reynolds_i64, 2**53 + 1, 1, 1)
    rejects(api.reynolds_i64, *[True, 1, 1])
    rejects(api.reynolds_i64, Fraction(1, 2), 1, 1)
    rejects(api.reynolds_i64, Fraction(1, 1), 1, 1)
    wide = [Fraction(0.01), Fraction(0.2), Fraction(1e-6)]
    assert bits(tuple(map(float, values(api.reynolds(*wide))))) == bits(
        api.reynolds(0.01, 0.2, 1e-6))
    assert api.reynolds(2**64, 2, 1) == Fraction(api.reynolds(float(2**64), 2.0, 1.0))
    assert api.reynolds(1.0, 2, 1) == api.reynolds(1.0, 2.0, 1.0)
    assert api.reynolds(1, 2, 1) == api.reynolds_ratio(1, 2, 1)
    try:
        numpy = importlib.import_module("numpy")
    except ModuleNotFoundError:
        # Test the caller-imported scalar type contract without adding a dependency.
        class Single(float):
            def __new__(cls, value: float) -> Self:
                return super().__new__(cls, struct.unpack("f", struct.pack("f", value))[0])
        numpy = ModuleType("numpy")
        numpy.__dict__["float32"] = Single
        sys.modules["numpy"] = numpy
    for name, (_, _, example) in forms.items():
        inputs = tuple(map(numpy.float32, example))
        assert bits(getattr(api, name)(*inputs)) == bits(getattr(api, name + "_f32")(*inputs))
    backend = getattr(api, "_native_pyo3", None)
    if backend is not None:
        for name, (parameters, _, example) in forms.items():
            if hasattr(backend, name) and hasattr(backend, name + "_f32"):
                plain = getattr(backend, name)
                dispatch = vars(runtime)["_dispatch"](plain, getattr(backend, name + "_f32"),
                                             getattr(api, name + "_ratio"), parameters)
                assert bits(dispatch(*example)) == bits(plain(*example))
                assert dispatch(*map(Fraction, example)) == getattr(api, name + "_ratio")(
                    *map(Fraction, example))
    print(f"PASS: {len(forms)} scalar functions, manifest coverage, precision and error edges")


coverage()
examples()
edges()
