# Copyright (c) 2026 Kevin J. Rice
"""Given the one-step reference data, verify the two curve-tank extended-period runs."""

from collections.abc import Callable
from ctypes import Structure, c_double, c_size_t, c_uint8
from pathlib import Path

import pyrmathfluidnetwork as api
import pytest
from pyrmathfluidnetwork._native import TYPES

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "eps_curve.tsv"
# The inputs of one_step in tests/eps_curve.rs: same network and same curve.
CURVE = [0.0, 0.0, 2.0, 10.0, 3.0, 30.0, 6.0, 45.0]
ROWS = [
    [float(v) for v in line.split("\t")]
    for line in DATA.read_text().splitlines()
    if not line.startswith(("#", "level"))
]


def _run(
    function: Callable[..., None],
    level: float,
    dt: float,
    counts: list[int],
    curve: list[float],
) -> float:
    """One step of the network of tests/eps_curve.rs; returns the new tank level."""
    keep: list = []

    def make(
        slice_name: str,
        item: type[Structure] | type[c_double] | type[c_size_t] | type[c_uint8],
        items: list,
    ) -> Structure:
        array = (item * max(len(items), 1))(*items)
        keep.append(array)
        return TYPES[slice_name](array, len(items))

    junctions = make(
        "Slice_RmJunction", TYPES["Junction"], [TYPES["Junction"](0.0, 0.0)]
    )
    fixed = make("Slice_RmFixedHead", TYPES["FixedHead"], [TYPES["FixedHead"](60.0)])
    tanks = make(
        "Slice_RmTank", TYPES["Tank"], [TYPES["Tank"](40.0, level, 0.0, 6.0, 3.0)]
    )
    pipes = make(
        "Slice_RmPipe",
        TYPES["Pipe"],
        [
            TYPES["Pipe"](1, 0, 400.0, 0.3, 120.0, 0.0, 1),
            TYPES["Pipe"](0, 2, 400.0, 0.3, 120.0, 0.0, 1),
        ],
    )
    pattern = make("Slice", TYPES["d"], [1.0])
    model = TYPES["EpsModel"](
        junctions, fixed, tanks, pipes, TYPES["Law"](0, 0.0), pattern, dt, dt, 1
    )
    curves = TYPES["EpsCurves"](
        make("Slice_z", TYPES["z"], counts), make("Slice", TYPES["d"], curve)
    )
    options = TYPES["Options"](1e-12, 100)
    scratch = make("Slice_u8", TYPES["b"], [0] * 8192)
    buffers = TYPES["EpsBuffers"](make("Slice", TYPES["d"], [0.0] * 64), scratch)
    outputs = [make("Slice", TYPES["d"], [0.0] * n) for n in (1, 2, 2)]
    function(model, curves, options, buffers, TYPES["EpsResults"](*outputs))
    return keep[-1][1]


@pytest.mark.parametrize("row", ROWS)
def test_both_runs_match_the_reference_data(row: list[float]) -> None:
    """Given a reference row, when both runs are called, then the level agrees to 1e-8."""
    for function, want in (
        (api.eps_run_curve_euler, row[2]),
        (api.eps_run_curve_trap, row[3]),
    ):
        assert _run(function, row[0], row[1], [4], CURVE) == pytest.approx(
            want, rel=1e-8
        )


@pytest.mark.parametrize("function", [api.eps_run_curve_euler, api.eps_run_curve_trap])
def test_a_curve_that_misses_the_tank_limits_raises(function: Callable[..., None]) -> None:
    """Given a short curve, when called, then InvalidInputError is raised."""
    with pytest.raises(api.InvalidInputError):
        _run(function, 2.0, 10.0, [2], [0.0, 0.0, 5.0, 9.0])
