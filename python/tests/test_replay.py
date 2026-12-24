# Copyright (c) 2026 Kevin J. Rice
"""Replay every native reference through the Python package with identical bits."""

import ctypes as ct
import importlib
import os
import struct
from collections.abc import Callable
from pathlib import Path
from types import ModuleType
from unittest.mock import patch

import pyrmathfluidnetwork as api
import pytest
from pyrmathfluidnetwork._native import TYPES

# The compiled extension has a stub but no Python source, so load it by name.
try:
    native_pyo3 = importlib.import_module("pyrmathfluidnetwork._native_pyo3")
except ImportError:  # archive replay: only the ctypes layer on the archive library runs
    native_pyo3 = None

# Native catalogue order; each entry maps to a public call and integer slot positions.
FUNCTIONS = {
    fields[0]: (getattr(api, fields[0]), tuple(map(int, fields[1:])))
    for fields in (
        line.split()
        for line in """
emitter_flow
pressure_demand
reynolds
darcy_friction_factor
darcy_weisbach_loss
colebrook_friction_factor
churchill_friction_factor
haaland_friction_factor
hazen_williams_resistance
hazen_williams_loss
work_len 0 1
check_slices
ldlt_solve
gga_solve
inp_counts
inp_read
flow_unit_factor 0
manning_loss
minor_loss
pipe_loss 0 2 3 8
pump_curve_one_point
pump_curve_three_points
pump_gain
pump_flow_at_head
tank_area
tank_volume
tank_step
pattern_factor
curve_tank_volume
curve_tank_level
tank_fill_time
curve_tank_fill_time
curve_tank_step
eps_run
""".strip().splitlines()
    )
}


def decode_bits(text: str) -> list[float]:
    """Decode protocol doubles, including promoted single precision values."""
    if text == "-":
        return []
    words = text.split(",")
    assert all(
        len(word) == 16 and set(word) <= set("0123456789abcdef") for word in words
    )
    return [struct.unpack(">d", bytes.fromhex(word))[0] for word in words]


def encode_bits(values: list) -> str:
    """Encode results exactly as the native reference writer does."""
    return ",".join(struct.pack(">d", value).hex() for value in values) or "-"


def read_rows() -> list[list[str]]:
    """Read and validate the complete protocol, failing if its input is absent."""
    path = os.environ.get("RICEMATH_FLUID_NETWORK_RESULTS")
    assert path, "RICEMATH_FLUID_NETWORK_RESULTS must name the native fixture results"
    rows, ended = [], False
    for line in Path(path).read_text().splitlines():
        assert not ended, "data after END"
        if line.startswith("END "):
            assert int(line[4:]) == len(rows), "END count differs from R count"
            ended = True
            continue
        row = line.split("\t")
        assert len(row) == 8, "expected eight reference fields"
        assert row[0] == "R"
        assert row[1] in {"f32", "f64"}
        assert int(row[3]) == len(rows), "case sequence"
        assert 0 <= int(row[2]) < len(FUNCTIONS), "unknown function number"
        decode_bits(row[4])
        decode_bits(row[5])
        rows.append(row)
    assert ended, "missing END"
    return rows


class Slots:
    """Decode fresh per-call values and retain all native array owners."""

    def __init__(self, values: list[float], suffix: str) -> None:
        """Keep the precision and cursor local to this call."""
        self.values, self.suffix, self.keep = values, suffix, []

    def take(self, count: int) -> list:
        """Consume exactly count values."""
        assert len(self.values) >= count, "short slot list"
        head, self.values = self.values[:count], self.values[count:]
        return head

    def size(self) -> int:
        """Read a protocol integer without floating point rounding."""
        value = self.take(1)[0]
        assert value >= 0, "negative integer slot"
        assert int(value) == value, "invalid integer slot"
        return int(value)

    def numbers(self) -> list:
        """Read a length-prefixed number array."""
        return self.take(self.size())

    def records(self, width: int) -> list[list]:
        """Read a length-prefixed array of fixed width records."""
        return [self.take(width) for _ in range(self.size())]

    def rest(self) -> list:
        """Consume the uncounted final argument."""
        return self.take(len(self.values))

    def record(self, kind: str, values: list) -> object:
        """Construct a typed record, preserving pipe integer fields."""
        if kind == "Pipe":
            values = [int(values[0]), int(values[1]), *values[2:6], int(values[6])]
        return TYPES[kind + self.suffix](*values)

    def array(self, kind: str, items: list) -> object:
        """Build a non-null slice with an owner retained until comparison ends."""
        element = (
            TYPES[kind + self.suffix]
            if kind
            else ct.c_float
            if self.suffix
            else ct.c_double
        )
        array = (element * len(items))(*items)
        self.keep.append(array)
        slice_kind = "Slice" if kind == "" else "Slice_Rm" + kind
        return TYPES[slice_kind + self.suffix](array, len(items))

    def models(self, kind: str, width: int) -> object:
        """Read model records into a typed slice."""
        return self.array(kind, [self.record(kind, row) for row in self.records(width)])

    def scratch(self) -> object:
        """Provide disjoint staging bytes sized from this call's slot count."""
        array = (ct.c_uint8 * (4096 + 512 * len(self.values)))()
        self.keep.append(array)
        return TYPES["Slice_u8"](array, len(array))

    def options(self) -> object:
        """Decode the numeric tolerance and integer iteration limit."""
        return TYPES["Options" + self.suffix](self.take(1)[0], self.size())


def network_arguments(slots: Slots, name: str) -> tuple[list, Callable]:
    """Decode network calls and collect every result in native protocol order."""
    scratch = slots.scratch()
    junctions, fixed = slots.models("Junction", 2), slots.models("FixedHead", 1)
    pipes = slots.models("Pipe", 7)
    net = TYPES["Network" + slots.suffix](junctions, fixed, pipes, scratch)
    configuration = []
    if name == "gga_solve":
        assert slots.size() == 0, "unexpected callback base"
        options = slots.options()
        pipe_loss = getattr(api, "pipe_loss" + slots.suffix)
        law = TYPES["Law" + slots.suffix](0, 0)

        def loss(index: int, flow: float) -> tuple:
            return pipe_loss(law, pipes.data[index], flow)

        configuration = [loss, options]
    work, heads, flows = slots.numbers(), slots.numbers(), slots.rest()

    def collect(result: object) -> list:
        return (
            heads + flows + [result.iterations, result.change] if configuration else []
        )

    return [net, *configuration, work, heads, flows], collect


def parser_arguments(slots: Slots) -> tuple[list, Callable]:
    """Decode text/tables and collect ID byte offsets, records and parser options."""
    scratch = slots.scratch()
    text = bytes(map(int, slots.numbers())).decode()
    fields, groups = [], []
    for kind in ("Junction", "FixedHead", "Tank", "Pipe"):
        count = slots.size()
        ids = slots.array("Text", [TYPES["Text"]() for _ in range(count)])
        records = slots.array(
            kind, [TYPES[kind + slots.suffix]() for _ in range(count)]
        )
        fields.extend([ids, records])
        groups.append((ids, records, kind))
    tables = TYPES["InpTables" + slots.suffix](*fields, scratch)

    def collect(result: object) -> list:
        values = []
        base = ct.addressof(vars(tables)["text_owner"])
        for ids, records, kind in groups:
            for index in range(ids.len):
                item = ids.data[index]
                values.extend([ct.cast(item.data, ct.c_void_p).value - base, item.len])
            for index in range(records.len):
                item = records.data[index]
                values.extend(
                    getattr(item, field)
                    for field, _ in TYPES[kind + slots.suffix]._fields_
                )
        return [*values, result.units, result.headloss]

    return [text, tables], collect


def eps_arguments(slots: Slots) -> tuple[list, Callable]:
    """Decode the extended period model, buffers and result arrays."""
    scratch = slots.scratch()
    layout = [
        slots.models(kind, width)
        for kind, width in (
            ("Junction", 2),
            ("FixedHead", 1),
            ("Tank", 5),
            ("Pipe", 7),
        )
    ]
    law = TYPES["Law" + slots.suffix](slots.size(), slots.take(1)[0])
    pattern = slots.array("", slots.numbers())
    model = TYPES["EpsModel" + slots.suffix](
        *layout,
        law,
        pattern,
        *slots.take(2),
        slots.size(),
    )
    options = slots.options()
    buffers = TYPES["EpsBuffers" + slots.suffix](
        slots.array("", slots.numbers()), scratch
    )
    slots.records(2)
    slots.records(1)
    arrays = [slots.array("", slots.numbers()) for _ in range(2)]
    arrays.append(slots.array("", slots.rest()))
    results = TYPES["EpsResults" + slots.suffix](*arrays)
    return [model, options, buffers, results], lambda _: [
        array.data[index] for array in arrays for index in range(array.len)
    ]


def arguments_for(name: str, slots: Slots) -> tuple[list, Callable | None]:
    """Adapt one wire call to the public Python signature and output order."""
    if name in {"check_slices", "gga_solve"}:
        return network_arguments(slots, name)
    if name == "inp_read":
        return parser_arguments(slots)
    if name == "eps_run":
        return eps_arguments(slots)
    if name == "inp_counts":
        return [bytes(map(int, slots.rest())).decode()], lambda result: list(
            vars(result).values()
        )
    if name == "ldlt_solve":
        matrix, rhs = slots.numbers(), slots.rest()
        return [matrix, rhs], lambda _: matrix + rhs
    return structured_arguments(name, slots), None


def structured_arguments(name: str, slots: Slots) -> list:
    """Group fixed records, curves and counted lists into public arguments."""
    head = []
    if name == "pipe_loss":
        head = [
            TYPES["Law" + slots.suffix](slots.size(), slots.take(1)[0]),
            slots.record("Pipe", slots.take(7)),
        ]
    elif name == "pump_curve_three_points":
        head = [[tuple(slots.take(2)) for _ in range(3)]]
    elif name in {"pump_gain", "pump_flow_at_head"}:
        head = [slots.take(3)]
    elif name.startswith("tank_"):
        head = [slots.record("Tank", slots.take(5))]
    elif name == "pattern_factor":
        head = [slots.numbers()]
    elif name.startswith("curve_"):
        head = [[tuple(row) for row in slots.records(2)]]
    return head + slots.rest()


def compare_row(row: list[str], layer: ModuleType = api) -> str:
    """Call one row through `layer` using fresh storage; return an empty string or a diagnostic."""
    name = tuple(FUNCTIONS)[int(row[2])]
    _, integers = FUNCTIONS[name]
    suffix = "_f32" if row[1] == "f32" else ""
    function = getattr(layer, name + suffix)
    values = decode_bits(row[4])
    for position in integers:
        assert int(values[position]) == values[position]
        values[position] = int(values[position])
    slots = Slots(values, suffix)
    arguments, collect = arguments_for(name, slots)
    assert not slots.values, "unconsumed slots"
    status, detail, results = 0, "-", []
    try:
        result = function(*arguments)
        results = (
            collect(result)
            if collect
            else list(result)
            if isinstance(result, tuple)
            else [result]
        )
    except layer.FluidNetworkError as error:
        status, detail = error.status, error.name or "-"
    actual = (encode_bits(results), status, detail)
    expected = (row[5], int(row[6]), row[7])
    return (
        ""
        if actual == expected
        else f"{row[1]} {name} case {row[3]}: {actual} != {expected}"
    )


def pyo3_rows() -> list[list[str]]:
    """Return reference rows for every pyo3 function in both precisions."""
    names = tuple(FUNCTIONS)
    suffixes = {"f64": "", "f32": "_f32"}
    return [
        row
        for row in read_rows()
        if hasattr(native_pyo3, names[int(row[2])] + suffixes[row[1]])
    ]


@pytest.mark.parametrize("layer", ["ctypes", "pyo3"])
def test_fixture_rows_replay(layer: str) -> None:
    """Given reference rows, when replayed through a layer, then bits, status and detail match."""
    if layer == "pyo3" and native_pyo3 is None:
        pytest.skip("no pyo3 module in this run")
    if layer == "ctypes":
        module, rows = api, read_rows()
    else:
        assert native_pyo3 is not None
        module, rows = native_pyo3, pyo3_rows()
    assert {row[1] for row in rows} == {"f64", "f32"}, "both precisions are replayed"
    differences = []
    for row in rows:
        difference = compare_row(row, module)
        if difference and len(differences) < 10:
            differences.append(difference)
    assert not differences, "\n".join(differences)


def test_every_function_covered() -> None:
    """Given the file, when decoded, then END and both precision catalogues agree."""
    rows = read_rows()
    assert {(row[1], int(row[2])) for row in rows} == {
        (precision, index)
        for precision in ("f64", "f32")
        for index in range(len(FUNCTIONS))
    }


def test_missing_results_fails() -> None:
    """Given an unset input variable, when read, then failure names the variable."""
    with patch.dict(os.environ):
        os.environ.pop("RICEMATH_FLUID_NETWORK_RESULTS", None)
        message = ""
        try:
            read_rows()
        except AssertionError as error:
            message = str(error)
        assert "RICEMATH_FLUID_NETWORK_RESULTS" in message


def test_invalid_reference_protocol() -> None:
    """Given truncated or inconsistent references, when read, then replay fails."""
    row = read_rows()[0]
    line = "\t".join(row)
    unknown = row.copy()
    unknown[2] = str(len(FUNCTIONS))
    inputs = (
        line,
        line + "\nEND 0",
        line + "\nEND 1\n" + line,
        "\t".join(unknown) + "\nEND 1",
        "\t".join(row[:-1]) + "\nEND 1",
    )
    for text in inputs:
        rejected = False
        with patch.object(Path, "read_text", return_value=text):
            try:
                read_rows()
            except AssertionError:
                rejected = True
        assert rejected, "invalid reference protocol must fail"
