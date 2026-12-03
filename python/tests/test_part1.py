# Copyright (c) 2026 Kevin J. Rice
"""Given native Rust bit references, verify demand calls and per-call errors."""

import os
import struct
from pathlib import Path
from unittest import TestCase

import pytest
import ricemath_fluid_network as api
from ricemath_fluid_network import _native as native
from ricemath_fluid_network._errors import ERRORS, check

EQ = TestCase().assertEqual

# Hex patterns are written by one run of Rust core functions, independently of ctypes.
ROWS = [
    line.split("\t")
    for line in Path(os.environ["RICEMATH_FLUID_NETWORK_RESULTS"]).read_text().splitlines()
    if line.startswith("R\t") and line.split("\t")[2] in {"0", "1"}
]


@pytest.mark.parametrize("row", [r for r in ROWS if r[6] == "0"])
def test_demand_bits(row: list[str]) -> None:
    """Given valid demands, when called, then both precisions retain Rust bits."""
    _, precision, index, _, arguments, expected, _, _ = row
    name = ("emitter_flow", "pressure_demand")[int(index)]

    def decode(text: str) -> list[float]:
        return [struct.unpack(">d", bytes.fromhex(h))[0] for h in text.split(",")]

    result = getattr(api, name + ("_f32" if precision == "f32" else ""))(*decode(arguments))
    code = "<f" if precision == "f32" else "<d"
    EQ([struct.pack(code, v) for v in result], [struct.pack(code, v) for v in decode(expected)])


@pytest.mark.parametrize("index", range(8))
def test_error_details(index: int) -> None:
    """Given each C kind, when checked, then marked numbers and metadata survive."""
    detail = native.TYPES["FluidnetworkErrorDetail"]()
    detail.code, detail.set = (2 << 8) | (index + 1), 31
    detail.field, detail.reason = b"field", b"reason"
    detail.expected, detail.found, detail.index = 3, 2, 1
    detail.expected_value, detail.found_value = 1.5, 2.5
    with pytest.raises(ERRORS[index]) as caught:
        check(detail.code, detail)
    error = caught.value
    EQ(
        (error.status, error.kind, error.name, error.reason, error.position),
        (detail.code, index + 1, "field", "reason", 1),
    )
    EQ((error.expected, error.found, error.index), (3, 2, 1))
    EQ((error.expected_value, error.found_value), (1.5, 2.5))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_native_error(suffix: str) -> None:
    """Given invalid input, when called, then the error retains C argument metadata."""
    with pytest.raises(api.InvalidInputError) as caught:
        getattr(api, "emitter_flow" + suffix)(-1.0, 0.5, 2.0)
    error = caught.value
    EQ(isinstance(error, ValueError), second=True)
    EQ((error.status, error.name, error.position), (257, "coefficient", 0))
    EQ(error.reason, "must be finite and not less than 0")
    EQ(error.expected, None)
