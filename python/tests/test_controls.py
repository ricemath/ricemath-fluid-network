# Copyright (c) 2026 Kevin J. Rice
"""Controls through ctypes agree with the Rust results of capi/tests/controls.rs."""

import pyrmathfluidnetwork as api
import pytest

SIMPLE = [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 30.0, 1.0, 2.0, 5.0, 2.0, 0.0, 0.0, 10.0]
RULES = [1.0, 3.0, 1.0, 1.0, 0.0, 0.0, 3.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0]
LINKS = [1.0, 1.0, 1.0, 2.0]
RECORDS = ([0.0], [50.0], SIMPLE, RULES)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_apply_time(suffix: str) -> None:
    """Given the records, when apply_time crosses time 10, then link 1 takes setting 5."""
    call = getattr(api, "controls_apply_time" + suffix)
    changed, links = call(*RECORDS, 5.0, 1, 10.0, LINKS)
    assert changed is True
    assert links == [1.0, 1.0, 1.0, 5.0]
    assert LINKS == [1.0, 1.0, 1.0, 2.0]


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_apply_pressure(suffix: str) -> None:
    """Given a head of 40 above the limit of 30, when apply_pressure runs, then link 0 closes."""
    call = getattr(api, "controls_apply_pressure" + suffix)
    changed, links = call(*RECORDS, [40.0], LINKS)
    assert changed is True
    assert links == [0.0, 1.0, 1.0, 2.0]


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_apply_rules(suffix: str) -> None:
    """Given the rule on the status of link 0, when apply_rules runs, then link 1 closes."""
    call = getattr(api, "controls_apply_rules" + suffix)
    changed, links = call(*RECORDS, [40.0], 0.0, LINKS)
    assert changed is True
    assert links == [1.0, 1.0, 0.0, 2.0]


def test_invalid_input_raises() -> None:
    """Given a link index outside the links, when apply_pressure runs, then InvalidInputError."""
    with pytest.raises(api.InvalidInputError):
        api.controls_apply_pressure(*RECORDS, [40.0], [1.0, 1.0])
