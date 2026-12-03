# Copyright (c) 2026 Kevin J. Rice
"""Given a built library, compare each part-one call with native Rust bits."""

import ast
import ctypes as ct
import inspect
import os
import struct
import sys
from dataclasses import astuple
from pathlib import Path
from unittest import TestCase

import pytest
import ricemath_fluid_network as api
from ricemath_fluid_network import _native as native
from ricemath_fluid_network._errors import ERRORS, check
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
        ),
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


def slice_of(kind: type, values: list) -> object:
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
        records.append(slice_of(native.TYPES["Slice_Rm" + name + suffix], rows))
    scratch = (ct.c_uint8 * (128 * (sum(r.len for r in records) + 1)))()
    return native.TYPES["Network" + suffix](
        *records,
        native.TYPES["Slice_u8"](scratch, len(scratch)),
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
                major = getattr(api, "hazen_williams_loss" + suffix)(
                    q,
                    pipe.length,
                    pipe.diameter,
                    pipe.roughness,
                )
                minor = (native.ctype("d", suffix) * 2)()
                detail = native.TYPES["FluidnetworkErrorDetail"]()
                status = getattr(native.LIB, "rm_fluidnetwork_minor_loss" + suffix)(
                    q,
                    pipe.diameter,
                    pipe.minor_loss,
                    ct.byref(minor),
                    ct.byref(detail),
                )
                EQ(status, 0)
                return tuple(
                    native.ctype("d", suffix)(x + y).value
                    for x, y in zip(major, minor, strict=True)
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
        return call_input(name, function, values, suffix)
    result = function(*(map(int, values) if name in {"work_len", "flow_unit_factor"} else values))
    return list(result) if isinstance(result, tuple) else [result]


def call_input(name: str, function: object, values: list, suffix: str) -> list:
    """Replay input counts and reads, including borrowed identifier offsets."""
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
                ),
            )
    scratch = (
        ct.c_uint8
        * (
            128
            * (
                sum(getattr(tables, f).len for f in ("junctions", "reservoirs", "tanks", "pipes"))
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
                    ct.cast(ids.data[i].data, ct.c_void_p).value - ct.addressof(tables.text_owner),
                    ids.data[i].len,
                ),
            )
        for i in range(records.len):
            result.extend(getattr(records.data[i], f) for f, _ in records.data[i]._fields_)
    return result + list(astuple(options))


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
        EQ(isinstance(error, ValueError), second=True)
    EQ(isinstance(error.reason, str), second=True)


def test_exports_and_version() -> None:
    """Given runtime exports, then stubs agree and version matches Cargo.toml."""
    tree = ast.parse((ROOT / "python/ricemath_fluid_network/__init__.pyi").read_text())
    declarations = {
        node.name: node for node in tree.body if isinstance(node, (ast.FunctionDef, ast.ClassDef))
    }
    declarations.update(
        {node.target.id: node for node in tree.body if isinstance(node, ast.AnnAssign)},
    )
    declarations.update(
        {
            alias.asname or alias.name: node
            for node in tree.body
            if isinstance(node, ast.ImportFrom)
            for alias in node.names
        },
    )
    for name in api.__all__:
        EQ(name in declarations, second=True)
        if name in {n + s for n in NAMES for s in ("", "_f32")}:
            EQ(
                list(inspect.signature(getattr(api, name)).parameters),
                [arg.arg for arg in declarations[name].args.args],
            )
    EQ(f'version = "{api.__version__}"' in (ROOT / "Cargo.toml").read_text(), second=True)


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing explicit path, then import fails in an independent process."""
    environment = dict(os.environ, RICEMATH_FLUID_NETWORK_LIB=str(tmp_path / "missing.so"))
    code = (
        "try:\n import ricemath_fluid_network\n"
        "except OSError as error:\n"
        " assert type(error).__name__ == 'LibraryNotFoundError'\n"
        " assert 'RICEMATH_FLUID_NETWORK_LIB' in str(error)\n"
        " assert 'target/release' in str(error)\n"
        "else:\n raise AssertionError('import succeeded')"
    )
    pid = os.posix_spawn(sys.executable, [sys.executable, "-c", code], environment)
    EQ(os.waitpid(pid, 0)[1], 0)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_callback_exception(suffix: str) -> None:
    """Given a callback exception, then that same object escapes the native call."""
    row = next(
        r for r in ROWS if r[1] == ("f32" if suffix else "f64") and r[2] == "13" and r[6] == "0"
    )
    values = numbers(row[4])
    net = network(values, suffix)
    problem = RuntimeError("callback failure")

    def fail(index: int, q: float) -> tuple:
        del index, q
        raise problem

    with pytest.raises(RuntimeError) as caught:
        getattr(api, "gga_solve" + suffix)(
            net,
            fail,
            native.TYPES["Options" + suffix](1e-4, 100),
            [0.0] * api.work_len(net.junctions.len, net.pipes.len),
            [0.0] * net.junctions.len,
            [0.0] * net.pipes.len,
        )
    EQ(caught.value is problem, second=True)


@pytest.mark.parametrize(
    ("suffix", "expected"),
    [
        (
            "",
            [
                "4010000000000000",
                "4000000000000000",
                "3fe0000000000000",
                "4000000000000000",
                "3ff0000000000000",
                "3ff0000000000000",
            ],
        ),
        ("_f32", ["40800000", "40000000", "3f000000", "40000000", "3f800000", "3f800000"]),
    ],
)
def test_second_core_probes(suffix: str, expected: list[str]) -> None:
    """Given second valid solve inputs, then outputs match another Rust core run."""
    a, b = [4.0, 2.0, 2.0, 3.0], [6.0, 5.0]
    getattr(api, "ldlt_solve" + suffix)(a, b)
    EQ([struct.pack(">f" if suffix else ">d", x).hex() for x in a + b], expected)
    EQ(getattr(api, "work_len" + suffix)(2, 3), 12)
    net = network([0.0, 2.0, 1.0, 2.0, 0.0], suffix)
    EQ(getattr(api, "check_slices" + suffix)(net, [], [], []), None)


@pytest.mark.parametrize("index", range(8))
def test_complete_error_detail(index: int) -> None:
    """Given each C kind and marked numbers, then all copied fields stay exact."""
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
    EQ(
        (error.expected, error.found, error.index, error.expected_value, error.found_value),
        (3, 2, 1, 1.5, 2.5),
    )


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_check_slices_preserves_inputs(suffix: str) -> None:
    """Given valid buffers, then validation leaves every caller value unchanged."""
    row = next(r for r in ROWS if r[1] == "f64" and r[2] == "13" and r[6] == "0")
    net = network(numbers(row[4]), suffix)
    buffers = [
        [0.1] * api.work_len(net.junctions.len, net.pipes.len),
        [0.1] * net.junctions.len,
        [0.1] * net.pipes.len,
    ]
    before = [buffer[:] for buffer in buffers]
    getattr(api, "check_slices" + suffix)(net, *buffers)
    EQ(buffers, before)
