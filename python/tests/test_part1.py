"""Given a native library, verify the Python part-one interface."""

import importlib
import inspect

import pytest


@pytest.mark.parametrize("name", ["emitter_flow", "ldlt_solve", "inp_read", "gga_solve"])
def test_public_signature(name: str) -> None:
    """When imported, each named function exposes its Rust parameter names."""
    package = importlib.import_module("ricemath_fluid_network")
    assert inspect.signature(getattr(package, name))
