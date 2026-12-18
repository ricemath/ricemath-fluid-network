# Copyright (c) 2026 Kevin J. Rice
"""Given the X32 section readers, verify ctypes calls against the exact unit definitions."""

import pyrmathfluidnetwork as api
import pytest
from pyrmathfluidnetwork._functions import FlowUnits
from pyrmathfluidnetwork._inp_sections import ValveKind

TEXT = (
    "[PATTERNS]\nP1 1 2 3\nP1 4\n\n[CURVES]\nC1 1 2\nC1 3 4\n\n"
    "[PUMPS]\nPU1 A B HEAD C1\n\n[VALVES]\nV1 A B 100 PRV 5 0\n\n"
    "[TIMES]\nDuration 2:00\n"
)
SUFFIXES = ("", "_f32")


@pytest.mark.parametrize("suffix", SUFFIXES)
def test_pattern_and_curve(suffix: str) -> None:
    """Given a pattern and a curve, when read, then counts and values come back."""
    out = [0.0] * 8
    count = getattr(api, "inp_pattern_read" + suffix)(TEXT, "P1", out)
    assert (count, out[:count]) == (4, [1.0, 2.0, 3.0, 4.0])
    points = [(0.0, 0.0)] * 4
    count = getattr(api, "inp_curve_read" + suffix)(TEXT, "C1", points)
    assert (count, points[:count]) == (2, [(1.0, 2.0), (3.0, 4.0)])


@pytest.mark.parametrize("suffix", SUFFIXES)
def test_short_buffer_raises(suffix: str) -> None:
    """Given a too short buffer, when read, then an error is raised."""
    with pytest.raises(api.FluidNetworkError):
        getattr(api, "inp_pattern_read" + suffix)(TEXT, "P1", [0.0])


@pytest.mark.parametrize("suffix", SUFFIXES)
def test_pump_valve_times(suffix: str) -> None:
    """Given pump, valve and times rows, when read, then fields and absence are reported."""
    pump = getattr(api, "inp_pump_read" + suffix)(TEXT, 0)
    assert (pump.id, pump.node1, pump.node2, pump.curve) == ("PU1", "A", "B", "C1")
    assert (pump.power, pump.speed) == (None, 1.0)
    assert getattr(api, "inp_pump_read" + suffix)(TEXT, 1) is None
    valve = getattr(api, "inp_valve_read" + suffix)(TEXT, 0)
    assert (valve.id, valve.kind) == ("V1", ValveKind.PRV)
    assert (valve.setting, valve.minor_loss) == (5.0, 0.0)
    assert getattr(api, "inp_valve_read" + suffix)(TEXT, 1) is None
    times = getattr(api, "inp_times_read" + suffix)(TEXT)
    assert (times.duration, times.hydraulic_step) == (7200.0, 3600.0)
    assert times.pattern_step == 3600.0


@pytest.mark.parametrize("suffix", SUFFIXES)
def test_factors(suffix: str) -> None:
    """Given the exact unit definitions, when factors are read, then they match."""
    length = getattr(api, "inp_length_factor" + suffix)
    diameter = getattr(api, "inp_diameter_factor" + suffix)
    assert length(FlowUnits.GPM) == pytest.approx(0.3048, rel=1e-6)
    assert length(FlowUnits.LPS) == 1.0
    assert diameter(FlowUnits.GPM) == pytest.approx(0.0254, rel=1e-6)
    assert diameter(FlowUnits.LPS) == pytest.approx(0.001, rel=1e-6)
