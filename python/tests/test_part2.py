# Copyright (c) 2026 Kevin J. Rice
"""Given native Rust bit references, verify the manning, minor, law, pump, tank and eps calls."""

import os
import struct
from collections import defaultdict
from pathlib import Path
from unittest import TestCase

import pytest

import pyrmathfluidnetwork as api
from pyrmathfluidnetwork._native import TYPES

# Catalogue order of the native reference writer, from the function manning_loss on.
NAMES = [
    "manning_loss",
    "minor_loss",
    "pipe_loss",
    "pump_curve_one_point",
    "pump_curve_three_points",
    "pump_gain",
    "pump_flow_at_head",
    "tank_area",
    "tank_volume",
    "tank_step",
    "pattern_factor",
    "curve_tank_volume",
    "curve_tank_level",
    "tank_fill_time",
    "curve_tank_fill_time",
    "curve_tank_step",
    "eps_run",
]
FIRST = 17
CASE = TestCase()
EQ = CASE.assertEqual


def _floats(text: str) -> list[float]:
    return [struct.unpack(">d", bytes.fromhex(h))[0] for h in text.split(",")]


def _select() -> tuple[list[list[str]], list[list[str]]]:
    """Return two valid rows and one error row per function and precision."""
    valid, errors = defaultdict(list), {}
    # Hex bit patterns are written by one run of the Rust core functions, independently of ctypes.
    # Single precision is compared as struct.pack("<f", v) of the same values.
    text = Path(os.environ["RICEMATH_FLUID_NETWORK_RESULTS"]).read_text()
    for line in text.splitlines():
        row = line.split("\t")
        if row[0] != "R" or not FIRST <= int(row[2]) < FIRST + len(NAMES):
            continue
        key = (row[1], row[2])
        if row[6] == "0":
            valid[key].append(row)
        else:
            errors.setdefault(key, row)
    return [r for rows in valid.values() for r in rows[:2]], list(errors.values())


VALID, ERRORS = _select()


class Flat:
    """Reader of the flat number layout of the native reference rows."""

    def __init__(self, values: list[float]) -> None:
        """Hold the numbers that are not read yet."""
        self.values = values

    def take(self, count: int) -> list[float]:
        """Read count numbers."""
        head, self.values = self.values[:count], self.values[count:]
        return head

    def size(self) -> int:
        """Read one count."""
        return int(self.take(1)[0])

    def records(self, width: int) -> list[list[float]]:
        """Read a count and then that many records."""
        return [self.take(width) for _ in range(self.size())]

    def numbers(self) -> list[float]:
        """Read a count and then that many numbers."""
        return self.take(self.size())

    def rest(self) -> list[float]:
        """Read all the numbers that are left."""
        return self.take(len(self.values))


def _slice(kind: str, suffix: str, items: list, keep: list) -> object:
    array = (TYPES[kind + suffix] * len(items))(*items)
    keep.append(array)
    return TYPES["Slice_Rm" + kind + suffix](array, len(items))


def _numbers(suffix: str, items: list[float], keep: list) -> tuple[object, list]:
    array = (TYPES["d" if not suffix else "f"] * len(items))(*items)
    keep.append(array)
    return TYPES["Slice" + suffix](array, len(items)), array


def _eps(flat: Flat, suffix: str) -> tuple[list, list]:
    """Build the four structures of an eps_run call and the arrays that receive results."""
    keep: list = []
    junctions = _slice(
        "Junction",
        suffix,
        [TYPES["Junction" + suffix](*r) for r in flat.records(2)],
        keep,
    )
    fixed = _slice(
        "FixedHead",
        suffix,
        [TYPES["FixedHead" + suffix](*r) for r in flat.records(1)],
        keep,
    )
    tanks = _slice(
        "Tank", suffix, [TYPES["Tank" + suffix](*r) for r in flat.records(5)], keep
    )
    pipes = [
        TYPES["Pipe" + suffix](int(r[0]), int(r[1]), *r[2:6], int(r[6]))
        for r in flat.records(7)
    ]
    kind, viscosity = flat.take(2)
    pattern, _ = _numbers(suffix, flat.numbers(), keep)
    step, hydraulic, steps = *flat.take(2), flat.size()
    tolerance, iterations = flat.take(2)
    options = TYPES["Options" + suffix](tolerance, int(iterations))
    work, _ = _numbers(suffix, flat.numbers(), keep)
    spare = (len(flat.records(2)) + len(flat.records(1))) * 32 + 64
    scratch = (TYPES["b"] * spare)()
    keep.append(scratch)
    buffers = TYPES["EpsBuffers" + suffix](work, TYPES["Slice_u8"](scratch, spare))
    law = TYPES["Law" + suffix](int(kind), viscosity)
    layout = (
        junctions,
        fixed,
        tanks,
        _slice("Pipe", suffix, pipes, keep),
        law,
        pattern,
    )
    model = TYPES["EpsModel" + suffix](*layout, step, hydraulic, steps)
    outputs = [_numbers(suffix, flat.numbers(), keep) for _ in range(2)]
    outputs.append(_numbers(suffix, flat.rest(), keep))
    results = TYPES["EpsResults" + suffix](*(s for s, _ in outputs))
    return [model, options, buffers, results], [a for _, a in outputs]


def _arguments(name: str, flat: list[float], suffix: str) -> tuple[list, list | None]:
    """Turn the flat layout of a reference row into the arguments of the Python call."""
    reader = Flat(flat)
    if name == "eps_run":
        return _eps(reader, suffix)
    if name == "pipe_loss":
        kind, viscosity = reader.take(2)
        start, end, *fields, opened = reader.take(7)
        pipe = TYPES["Pipe" + suffix](int(start), int(end), *fields, int(opened))
        return [TYPES["Law" + suffix](int(kind), viscosity), pipe, *reader.rest()], None
    head: list = []
    if name == "pump_curve_three_points":
        head = [[reader.take(2) for _ in range(3)]]
    elif name in {"pump_gain", "pump_flow_at_head"}:
        head = [reader.take(3)]
    elif name == "pattern_factor":
        head = [reader.numbers()]
    elif name.startswith("tank_"):
        head = [TYPES["Tank" + suffix](*reader.take(5))]
    elif name.startswith("curve_"):
        head = [reader.records(2)]
    return head + reader.rest(), None


def _call(row: list[str]) -> tuple[object, list | None]:
    suffix = "_f32" if row[1] == "f32" else ""
    name = NAMES[int(row[2]) - FIRST]
    arguments, outputs = _arguments(name, _floats(row[4]), suffix)
    return getattr(api, name + suffix)(*arguments), outputs


def _flat(result: object, outputs: list | None) -> list[float]:
    if outputs is not None:
        return [v for array in outputs[:3] for v in array]
    return list(result) if isinstance(result, tuple) else [result]


@pytest.mark.parametrize(
    "row", VALID, ids=lambda r: f"{NAMES[int(r[2]) - FIRST]}-{r[1]}-{r[3]}"
)
def test_bits(row: list[str]) -> None:
    """Given valid inputs, when called, then the result keeps the Rust core bits."""
    code = "<f" if row[1] == "f32" else "<d"
    result, outputs = _call(row)
    got = [struct.pack(code, v) for v in _flat(result, outputs)]
    EQ(got, [struct.pack(code, v) for v in _floats(row[5])])


@pytest.mark.parametrize(
    "row", ERRORS, ids=lambda r: f"{NAMES[int(r[2]) - FIRST]}-{r[1]}-{r[3]}"
)
def test_error(row: list[str]) -> None:
    """Given an error input, when called, then the class carries the C code and detail."""
    with pytest.raises(api.FluidNetworkError) as caught:
        _call(row)
    error = caught.value
    EQ(error.status, int(row[6]))
    assert row[7] in {"-", error.name}
    assert isinstance(error.position, int)
    assert error.reason
