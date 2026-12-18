# Copyright (c) 2026 Kevin J. Rice
"""Compare every reference call in eight threads with its serial result."""

from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pyrmathfluidnetwork as api

from .test_replay import (
    FUNCTIONS,
    Slots,
    arguments_for,
    decode_bits,
    encode_bits,
    read_rows,
)


def outcome(row: list[str]) -> tuple:
    """Run a reference call with fresh storage and retain exact bits or error identity."""
    name = tuple(FUNCTIONS)[int(row[2])]
    _, integers = FUNCTIONS[name]
    suffix = "_f32" if row[1] == "f32" else ""
    values = decode_bits(row[4])
    for position in integers:
        values[position] = int(values[position])
    slots = Slots(values, suffix)
    arguments, collect = arguments_for(name, slots)
    assert not slots.values
    try:
        result = getattr(api, name + suffix)(*arguments)
    except api.FluidNetworkError as error:
        return type(error), error.status, error.name
    results = (
        collect(result)
        if collect
        else list(result)
        if isinstance(result, tuple)
        else [result]
    )
    return (encode_bits(results),)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when all rows run four times, then serial bits agree in 20 s."""
    started = monotonic()
    rows = read_rows()
    assert {(row[1], int(row[2])) for row in rows} == {
        (precision, index)
        for precision in ("f64", "f32")
        for index in range(len(FUNCTIONS))
    }
    serial = [outcome(row) for row in rows]
    # The C library has no state; each call makes its own detail struct.
    # ctypes releases the lock during native calls; buffers belong to each invocation.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for index, actual in enumerate(pool.map(outcome, rows * 4)):
            assert actual == serial[index % len(rows)], rows[index % len(rows)][:4]
    assert monotonic() - started < 20
