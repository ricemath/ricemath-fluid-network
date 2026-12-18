# Copyright (c) 2026 Kevin J. Rice
"""Given the X31 quality and tank event calls, when called, then they match the closed forms of Rust."""

import math

import pyrmathfluidnetwork as api
import pytest
from pyrmathfluidnetwork._native import TYPES


def test_quality_closed_forms() -> None:
    """Given test numbers, when quality calls run, then they equal the Rust formulas."""
    assert api.bulk_decay(8.0, 0.1, 3.0) == pytest.approx(8.0 * math.exp(-0.3), rel=1e-12)
    assert api.node_mix([1.0, 2.0, 3.0], [4.0, 1.0, 2.0]) == pytest.approx(2.0, rel=1e-12)
    assert api.tank_fifo_outflow([1.0, 2.0, 3.0], [4.0, 1.0, 2.0], 2.5) == pytest.approx(
        (4.0 * 1.0 + 1.0 * 1.5) / 2.5, rel=1e-12
    )
    assert api.tank_cmix_step(100.0, 1.0, 3.0, 0.5, 0.5, 60.0) == pytest.approx(
        3.0 + (1.0 - 3.0) * math.exp(-0.5 * 60.0 / 100.0), rel=1e-12
    )
    assert api.bulk_decay_f32(8.0, 0.1, 3.0) == pytest.approx(8.0 * math.exp(-0.3), rel=1e-5)


def test_quality_errors() -> None:
    """Given a zero total inflow, when node_mix runs, then it raises the input error."""
    with pytest.raises(api.InvalidInputError):
        api.node_mix([0.0, 0.0], [1.0, 1.0])


def test_tank_events() -> None:
    """Given a cylinder and a curve, when LIN event calls run, then the time is gap / inflow."""
    tank = TYPES["Tank"](0.0, 1.0, 0.0, 5.0, 4.0)
    area = math.pi * 4.0**2 / 4.0
    time, found = api.tank_event_time_lin(tank, 1.0, 3.0, 2.0)
    assert found == 1.0
    assert time == pytest.approx(2.0 * area / 2.0, rel=1e-12)
    time, found = api.curve_tank_event_time_lin([(0.0, 0.0), (4.0, 8.0)], 1.0, 3.0, 2.0)
    assert (found, time) == (1.0, pytest.approx(2.0 * 2.0 / 2.0, rel=1e-12))
    assert api.curve_tank_event_time_lin([(0.0, 0.0), (4.0, 8.0)], 1.0, 3.0, -2.0) == (0.0, 0.0)
    assert api.event_step(10.0, 4.0, 1) == 4.0
    assert api.event_step(10.0, 99.0, 0) == 10.0
