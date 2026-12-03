# Copyright (c) 2026 Kevin J. Rice
"""Given a built library, compare each part-one call with native Rust bits."""

import ast
import ctypes as ct
import inspect
import os
import struct
from dataclasses import astuple
from pathlib import Path
from unittest import TestCase

import pytest
import ricemath_fluid_network as api
from ricemath_fluid_network import _native as native
from ricemath_fluid_network._functions import PARAMETERS

ROOT = Path(__file__).resolve().parents[2]
EQ = TestCase().assertEqual
NAMES = [row.split()[0] for row in PARAMETERS.strip().splitlines()]
# Hex bit patterns come from one execution of native Rust core functions, not the C binding.
ROWS = [
    line.split("\t")
    for line in Path(
        os.environ.get(
            "RICEMATH_FLUID_NETWORK_RESULTS",
            ROOT / "target/python/fixture_results.tsv",
        )
    )
    .read_text()
    .splitlines()
    if line.startswith("R\t")
]


def numbers(hexes: str) -> list[float]:
    """Decode the Rust example's f64 transport, including exact widened f32 values."""
    return (
        [] if hexes == "-" else [struct.unpack(">d", bytes.fromhex(h))[0] for h in hexes.split(",")]
    )


def slice_of(kind: type, values: list, suffix: str) -> object:
    """Keep the array alive through the ctypes aggregate's reference ownership."""
    return kind((dict(kind._fields_)["data"]._type_ * len(values))(*values), len(values))


def network(values: list, suffix: str) -> tuple:
    """Decode records and reserve the C boundary's documented scratch allowance."""
    records = []
    for name, width in (("Junction", 2), ("FixedHead", 1), ("Pipe", 7)):
        count = int(values.pop(0))
        rows = []
        for _ in range(count):
            row, values[:] = values[:width], values[width:]
            if name == "Pipe":
                row[0], row[1], row[-1] = int(row[0]), int(row[1]), int(row[-1])
            rows.append(native.TYPES[name + suffix](*row))
        records.append(slice_of(native.TYPES["Slice_Rm" + name + suffix], rows, suffix))
    scratch = (ct.c_uint8 * (128 * (sum(r.len for r in records) + 1)))()
    return native.TYPES["Network" + suffix](
        *records, native.TYPES["Slice_u8"](scratch, len(scratch))
    )


def take(values: list) -> list:
    """Take a length-prefixed numeric list."""
    count = int(values.pop(0))
    result, values[:] = values[:count], values[count:]
    return result


def call_row(index: int, values: list, suffix: str) -> list:
    """Adapt fixture transport to the documented Python arguments and results."""
    name = NAMES[index]
    function = getattr(api, name + suffix)
    if name in {"check_slices", "gga_solve"}:
        net = network(values, suffix)
        extra = []
        if name == "gga_solve":
            values.pop(0)
            options = native.TYPES["Options" + suffix](values.pop(0), int(values.pop(0)))

            def loss(k: int, q: float) -> tuple:
                pipe = net.pipes.data[k]
                return getattr(api, "hazen_williams_loss" + suffix)(
                    q, pipe.length, pipe.diameter, pipe.roughness
                )

            extra = [loss, options]
        work, heads, flows = take(values), take(values), values
        result = function(net, *extra, work, heads, flows)
        return heads + flows + list(astuple(result)) if extra else []
    if name == "ldlt_solve":
        a, b = take(values), values
        function(a, b)
        return a + b
    if name.startswith("inp_"):
        text = bytes(map(int, take(values) if name == "inp_read" else values)).decode()
        if name == "inp_counts":
            return list(astuple(function(text)))
        tables = native.TYPES["InpTables" + suffix]()
        for group, record in zip(
            ("junction", "reservoir", "tank", "pipe"),
            ("Junction", "FixedHead", "Tank", "Pipe"),
            strict=True,
        ):
            count = int(values.pop(0))
            for field, kind in (
                (group + "_ids", "Slice_RmText"),
                (group + "s", "Slice_Rm" + record + suffix),
            ):
                setattr(
                    tables,
                    field,
                    slice_of(
                        native.TYPES[kind],
                        [dict(native.TYPES[kind]._fields_)["data"]._type_() for _ in range(count)],
                        suffix,
                    ),
                )
        scratch = (
            ct.c_uint8
            * (
                128
                * (
                    sum(
                        getattr(tables, f).len
                        for f in ("junctions", "reservoirs", "tanks", "pipes")
                    )
                    + 1
                )
            )
        )()
        tables.scratch = native.TYPES["Slice_u8"](scratch, len(scratch))
        options = function(text, tables)
        result = []
        for group in ("junction", "reservoir", "tank", "pipe"):
            ids, records = getattr(tables, group + "_ids"), getattr(tables, group + "s")
            for i in range(ids.len):
                result.extend(
                    (
                        ct.cast(ids.data[i].data, ct.c_void_p).value
                        - ct.addressof(tables.text_owner),
                        ids.data[i].len,
                    )
                )
            for i in range(records.len):
                result.extend(getattr(records.data[i], f) for f, _ in records.data[i]._fields_)
        return result + list(astuple(options))
    result = function(*(map(int, values) if name in {"work_len", "flow_unit_factor"} else values))
    return list(result) if isinstance(result, tuple) else [result]


@pytest.mark.parametrize(
    "row",
    [r for r in ROWS if int(r[2]) < len(NAMES) and r[6] == "0"],
    ids=lambda r: f"{r[1]}-{NAMES[int(r[2])]}-{r[3]}",
)
def test_rust_bits(row: list[str]) -> None:
    """Given valid inputs, when called, then every output matches Rust bits exactly."""
    _, precision, index, _, args, expected, _, _ = row
    actual = call_row(int(index), numbers(args), "_f32" if precision == "f32" else "")
    format_code = "<f" if precision == "f32" else "<d"
    EQ(
        [struct.pack(format_code, float(x)) for x in actual],
        [struct.pack(format_code, x) for x in numbers(expected)],
    )


@pytest.mark.parametrize(
    "row",
    [r for r in ROWS if int(r[2]) < len(NAMES) and r[6] != "0"],
    ids=lambda r: f"{r[1]}-{NAMES[int(r[2])]}-{r[3]}",
)
def test_error_detail(row: list[str]) -> None:
    """Given invalid inputs, then status and argument metadata survive unchanged."""
    _, precision, index, _, args, _, status, field = row
    with pytest.raises(api.FluidNetworkError) as caught:
        call_row(int(index), numbers(args), "_f32" if precision == "f32" else "")
    error = caught.value
    EQ(
        (error.status, error.name, error.position),
        (
            int(status),
            "" if field == "-" else field,
            (int(status) >> 8) - 1 if int(status) >= (1 << 8) else None,
        ),
    )
    EQ(error.kind_name, native.LIB.rm_fluidnetwork_error_kind_name(error.status).decode())
    if error.kind == 1:
        EQ(isinstance(error, ValueError), True)
    EQ(isinstance(error.reason, str), True)


def test_exports_and_version() -> None:
    """Given runtime exports, then stubs agree and version matches Cargo.toml."""
    tree = ast.parse((ROOT / "python/ricemath_fluid_network/__init__.pyi").read_text())
    declarations = {
        node.name: node for node in tree.body if isinstance(node, (ast.FunctionDef, ast.ClassDef))
    }
    declarations.update(
        {node.target.id: node for node in tree.body if isinstance(node, ast.AnnAssign)}
    )
    declarations.update(
        {
            alias.asname or alias.name: node
            for node in tree.body
            if isinstance(node, ast.ImportFrom)
            for alias in node.names
        }
    )
    for name in api.__all__:
        EQ(name in declarations, True)
        if name in {n + s for n in NAMES for s in ("", "_f32")}:
            EQ(
                list(inspect.signature(getattr(api, name)).parameters),
                [arg.arg for arg in declarations[name].args.args],
            )
    EQ(f'version = "{api.__version__}"' in (ROOT / "Cargo.toml").read_text(), True)
