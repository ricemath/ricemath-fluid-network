# Copyright (c) 2026 Kevin J. Rice
"""Typed calls for the remaining .inp sections, unit factors, whole-network SI conversion, writer."""

import ctypes as ct
import enum
from collections.abc import Callable
from dataclasses import dataclass
from functools import partial
from typing import Any

from ._errors import Dynamic, check
from ._functions import FlowUnits
from ._native import LIB, TYPES, ctype

ValveKind = enum.IntEnum("ValveKind", "PRV PSV PBV FCV TCV GPV", start=0)


@dataclass(frozen=True)
class InpPump:
    """One pump row; `curve` is None when absent, `power` is None unless given."""

    id: str
    node1: str
    node2: str
    curve: str | None
    power: float | None
    speed: float


@dataclass(frozen=True)
class InpValve:
    """One valve row."""

    id: str
    node1: str
    node2: str
    diameter: float
    kind: ValveKind
    setting: float
    minor_loss: float


@dataclass(frozen=True)
class InpTimes:
    """TIMES section values in seconds."""

    duration: float
    hydraulic_step: float
    pattern_step: float


def _bytes(value: str) -> tuple[Any, int]:
    raw = value.encode()
    return (ct.c_uint8 * max(len(raw), 1)).from_buffer_copy(raw or b"\0"), len(raw)


def _call(native: Any, args: list[Any]) -> None:
    detail = TYPES["FluidnetworkErrorDetail"]()
    check(native(*args, ct.byref(detail)), detail)


def _prototype(name: str, suffix: str, argtypes: list[Any]) -> Any:
    native = getattr(LIB, "rm_fluidnetwork_" + name + suffix)
    native.restype = ct.c_int32
    native.argtypes = [*argtypes, ct.POINTER(TYPES["FluidnetworkErrorDetail"])]
    return native


def _record(kind: str, suffix: str, number: Any) -> type:
    text = TYPES["Text"]
    fields = {
        "pump": [
            ("found", ct.c_int32),
            ("id", text),
            ("node1", text),
            ("node2", text),
            ("curve", text),
            ("has_power", ct.c_int32),
            ("power", number),
            ("speed", number),
        ],
        "valve": [
            ("found", ct.c_int32),
            ("id", text),
            ("node1", text),
            ("node2", text),
            ("diameter", number),
            ("kind", ct.c_int32),
            ("setting", number),
            ("minor_loss", number),
        ],
        "times": [
            ("duration", number),
            ("hydraulic_step", number),
            ("pattern_step", number),
        ],
    }[kind]
    return type("Inp" + kind + suffix, (ct.Structure,), {"_fields_": fields})


def _plain(row: Any) -> dict[str, Any]:
    """Row fields as plain values; empty text is None for curve, absent power is None."""
    out = {}
    for name, _ in row._fields_:
        value = getattr(row, name)
        out[name] = (
            ct.string_at(value.data, value.len).decode()
            if hasattr(value, "len")
            else value
        )
    if "curve" in out:
        out["curve"] = out["curve"] or None
    if not out.pop("has_power", 1):
        out["power"] = None
    if "kind" in out:
        out["kind"] = ValveKind(out["kind"])
    return out


def _series(native: Any, element: Any, text: str, name: str, out: list[Any]) -> int:
    buffer = (element * max(len(out), 1))(*out)
    count = ct.c_size_t()
    _call(native, [*_bytes(text), *_bytes(name), buffer, len(out), ct.byref(count)])
    out[: count.value] = [
        tuple(x) if hasattr(x, "__len__") else x for x in buffer[: count.value]
    ]
    return count.value


def _row(native: Any, record: type, build: Any, text: str, *index: int) -> Any:
    row = record()
    _call(native, [*_bytes(text), *index, ct.byref(row)])
    if not getattr(row, "found", 1):
        return None
    fields = _plain(row)
    fields.pop("found", None)
    return build(**fields)


def _factor(native: Any, number: Any, units: int) -> float:
    out = number()
    _call(native, [int(FlowUnits(units)), ct.byref(out)])
    return out.value


def _write(native: Any, options: Dynamic, tables: Dynamic, out: bytearray) -> int:
    buffer = (ct.c_uint8 * max(len(out), 1)).from_buffer(out)
    written = ct.c_size_t()
    _call(native, [options, tables, buffer, len(out), ct.byref(written)])
    return written.value


def _convert(native: Any, units: int, tables: Dynamic) -> None:
    _call(native, [int(FlowUnits(units)), tables])


def _make(suffix: str) -> dict[str, Callable[..., Any]]:
    number: Any = ctype("d", suffix)
    bp, sz = ct.POINTER(ct.c_uint8), ct.c_size_t
    ta, tail, one = [bp, sz], [sz, ct.POINTER(sz)], [ct.c_int32, ct.POINTER(number)]
    rec = {k: _record(k, suffix, number) for k in ("pump", "valve", "times")}
    tables, series = TYPES["InpTables" + suffix], [*ta, *ta]
    protos = {
        "inp_pattern_read": [*series, ct.POINTER(number), *tail],
        "inp_curve_read": [*series, ct.POINTER(number * 2), *tail],
        "inp_pump_read": [*ta, sz, ct.POINTER(rec["pump"])],
        "inp_valve_read": [*ta, sz, ct.POINTER(rec["valve"])],
        "inp_times_read": [*ta, ct.POINTER(rec["times"])],
        "inp_length_factor": one,
        "inp_diameter_factor": one,
        "inp_convert_si": [ct.c_int32, tables],
        "inp_write": [TYPES["InpOptions"], tables, bp, sz, ct.POINTER(sz)],
    }
    n = {k: _prototype(k, suffix, v) for k, v in protos.items()}
    return {
        "inp_pattern_read": partial(_series, n["inp_pattern_read"], number),
        "inp_curve_read": partial(_series, n["inp_curve_read"], number * 2),
        "inp_pump_read": partial(_row, n["inp_pump_read"], rec["pump"], InpPump),
        "inp_valve_read": partial(_row, n["inp_valve_read"], rec["valve"], InpValve),
        "inp_times_read": partial(_row, n["inp_times_read"], rec["times"], InpTimes),
        "inp_length_factor": partial(_factor, n["inp_length_factor"], number),
        "inp_diameter_factor": partial(_factor, n["inp_diameter_factor"], number),
        "inp_convert_si": partial(_convert, n["inp_convert_si"]),
        "inp_write": partial(_write, n["inp_write"]),
    }


FUNCTIONS: dict[str, Callable[..., Any]] = {}
for _suffix in ("", "_f32"):
    for _name, _function in _make(_suffix).items():
        _function.__name__ = _name + _suffix
        FUNCTIONS[_name + _suffix] = _function
