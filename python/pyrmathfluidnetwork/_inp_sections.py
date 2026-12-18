# Copyright (c) 2026 Kevin J. Rice
"""Typed calls for the remaining .inp sections, unit factors, whole-network SI conversion, writer."""

import ctypes as ct
import enum
from collections.abc import Callable
from dataclasses import dataclass
from typing import Any

from ._errors import Dynamic, check
from ._functions import FlowUnits
from ._native import LIB, TYPES, ctype


class ValveKind(enum.IntEnum):
    """Valve kind codes of the C interface."""

    PRV = 0
    PSV = 1
    PBV = 2
    FCV = 3
    TCV = 4
    GPV = 5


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


def _string(text: Any) -> str:
    return ct.string_at(text.data, text.len).decode() if text.data else ""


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


def _make(suffix: str) -> dict[str, Callable[..., Any]]:
    number: Any = ctype("d", suffix)
    byte_ptr = ct.POINTER(ct.c_uint8)
    sz = ct.c_size_t
    text_args = [byte_ptr, sz]
    pump_t, valve_t, times_t = (_record(k, suffix, number) for k in ("pump", "valve", "times"))
    tables_t = TYPES["InpTables" + suffix]

    pattern = _prototype(
        "inp_pattern_read", suffix, [*text_args, *text_args, ct.POINTER(number), sz, ct.POINTER(sz)]
    )
    curve = _prototype(
        "inp_curve_read",
        suffix,
        [*text_args, *text_args, ct.POINTER(number * 2), sz, ct.POINTER(sz)],
    )
    pump = _prototype("inp_pump_read", suffix, [*text_args, sz, ct.POINTER(pump_t)])
    valve = _prototype("inp_valve_read", suffix, [*text_args, sz, ct.POINTER(valve_t)])
    times = _prototype("inp_times_read", suffix, [*text_args, ct.POINTER(times_t)])
    length = _prototype("inp_length_factor", suffix, [ct.c_int32, ct.POINTER(number)])
    diameter = _prototype("inp_diameter_factor", suffix, [ct.c_int32, ct.POINTER(number)])
    convert = _prototype("inp_convert_si", suffix, [ct.c_int32, tables_t])
    write = _prototype(
        "inp_write", suffix, [TYPES["InpOptions"], tables_t, byte_ptr, sz, ct.POINTER(sz)]
    )

    def inp_pattern_read(text: str, pattern_id: str, out: list[float]) -> int:
        buffer = (number * max(len(out), 1))(*out)
        count = sz()
        _call(pattern, [*_bytes(text), *_bytes(pattern_id), buffer, len(out), ct.byref(count)])
        out[: count.value] = buffer[: count.value]
        return count.value

    def inp_curve_read(text: str, curve_id: str, out: list[Any]) -> int:
        buffer = ((number * 2) * max(len(out), 1))(*[(p[0], p[1]) for p in out])
        count = sz()
        _call(curve, [*_bytes(text), *_bytes(curve_id), buffer, len(out), ct.byref(count)])
        out[: count.value] = [tuple(buffer[i]) for i in range(count.value)]
        return count.value

    def inp_pump_read(text: str, index: int) -> InpPump | None:
        row = pump_t()
        _call(pump, [*_bytes(text), index, ct.byref(row)])
        if not row.found:
            return None
        return InpPump(
            _string(row.id),
            _string(row.node1),
            _string(row.node2),
            _string(row.curve) if row.curve.data else None,
            row.power if row.has_power else None,
            row.speed,
        )

    def inp_valve_read(text: str, index: int) -> InpValve | None:
        row = valve_t()
        _call(valve, [*_bytes(text), index, ct.byref(row)])
        if not row.found:
            return None
        return InpValve(
            _string(row.id),
            _string(row.node1),
            _string(row.node2),
            row.diameter,
            ValveKind(row.kind),
            row.setting,
            row.minor_loss,
        )

    def inp_times_read(text: str) -> InpTimes:
        row = times_t()
        _call(times, [*_bytes(text), ct.byref(row)])
        return InpTimes(row.duration, row.hydraulic_step, row.pattern_step)

    def factor(native: Any) -> Callable[[int], float]:
        def call(units: int) -> float:
            out = number()
            _call(native, [int(FlowUnits(units)), ct.byref(out)])
            return out.value

        return call

    def inp_convert_si(units: int, tables: Dynamic) -> None:
        _call(convert, [int(FlowUnits(units)), tables])

    def inp_write(options: Dynamic, tables: Dynamic, out: bytearray) -> int:
        buffer = (ct.c_uint8 * max(len(out), 1)).from_buffer(out)
        written = sz()
        _call(write, [options, tables, buffer, len(out), ct.byref(written)])
        return written.value

    return {
        "inp_pattern_read": inp_pattern_read,
        "inp_curve_read": inp_curve_read,
        "inp_pump_read": inp_pump_read,
        "inp_valve_read": inp_valve_read,
        "inp_times_read": inp_times_read,
        "inp_length_factor": factor(length),
        "inp_diameter_factor": factor(diameter),
        "inp_convert_si": inp_convert_si,
        "inp_write": inp_write,
    }


FUNCTIONS: dict[str, Callable[..., Any]] = {}
for _suffix in ("", "_f32"):
    for _name, _function in _make(_suffix).items():
        _function.__name__ = _name + _suffix
        FUNCTIONS[_name + _suffix] = _function
