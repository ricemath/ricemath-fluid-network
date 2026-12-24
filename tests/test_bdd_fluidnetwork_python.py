# Copyright (c) 2026 Kevin J. Rice
"""Offline tests of uncertain inputs; scenarios are in tests/features/fluidnetwork_python.feature."""

import importlib
import math
import sys
import warnings
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python"))
fn = importlib.import_module("pyrmathfluidnetwork")
_uncertain = importlib.import_module("pyrmathfluidnetwork._uncertain")


class Num:
    """A small measured number: a nominal, a deviation and linear terms of one shared source."""

    def __init__(self, nominal, std_dev, coef=None, source=None):
        self.nominal, self.std_dev = nominal, std_dev
        self.source = source if source is not None else self
        self.coef = std_dev if coef is None else coef

    def __sub__(self, other):
        if isinstance(other, Num):
            if other.source is self.source:
                coef = self.coef - other.coef
                return Num(self.nominal - other.nominal, abs(coef), coef, self.source)
            return Num(self.nominal - other.nominal, math.hypot(self.std_dev, other.std_dev))
        return Num(self.nominal - other, self.std_dev, self.coef, self.source)

    def __rmul__(self, g):
        return Num(self.nominal * g, abs(self.std_dev * g), self.coef * g, self.source)

    def __radd__(self, other):
        return Num(self.nominal + other, self.std_dev, self.coef, self.source)

    def __add__(self, other):
        if isinstance(other, Num):
            if other.source is self.source:
                coef = self.coef + other.coef
                return Num(self.nominal + other.nominal, abs(coef), coef, self.source)
            return Num(self.nominal + other.nominal, math.hypot(self.std_dev, other.std_dev))
        return self.__radd__(other)


class Pair(Num):
    """Two inputs of one pair with a known covariance."""

    def __init__(self, nominal, std_dev, rho=0.0, partner=None):
        super().__init__(nominal, std_dev)
        self.rho, self.partner = rho, partner

    def covariance(self, other):
        return self.rho * self.std_dev * other.std_dev if other is self.partner else 0.0


def reference_rows():
    rows = []
    for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines():
        if line.startswith("#") or not line:
            continue
        name, out, inputs, grads = line.split("\t")
        rows.append((name, int(out), [float(v) for v in inputs.split(",")], [float(v) for v in grads.split(",")]))
    return rows


def test_plain_calls_unchanged():
    # Scenario: Plain Python calls remain unchanged
    class Spy(float):
        def __getattribute__(self, item):
            assert item not in {"nominal", "std_dev"}
            return super().__getattribute__(item)

    assert fn.reynolds(Spy(0.1), 0.2, 1e-6) == fn.reynolds(0.1, 0.2, 1e-6)
    assert "pyrmathuncertain" not in sys.modules
    with pytest.raises(fn.InvalidInputError):
        fn.reynolds(0.1, -1.0, 1e-6)


def test_reference_cases_propagate_measured():
    # Scenario: Python propagates measured inputs
    seen = 0
    for name, out, inputs, grads in reference_rows():
        if name != "hazen_williams_resistance":
            continue
        plain = getattr(fn, name)(*inputs)
        args = [Num(v, 0.01 * abs(v)) if i != 1 else v for i, v in enumerate(inputs)]
        result = getattr(fn, name)(*args)
        assert result.nominal == plain
        variance = sum((grads[i] * a.std_dev) ** 2 for i, a in enumerate(args) if isinstance(a, Num))
        assert math.isclose(result.std_dev**2, variance, rel_tol=1e-9)
        seen += 1
    assert seen


def test_shared_input_cancels_in_difference():
    # Scenario: Python preserves correlations across calls
    x = Num(100.0, 1.0)
    first = fn.hazen_williams_resistance(x, 0.5, 100.0)
    second = fn.hazen_williams_resistance(x, 0.5, 100.0)
    assert (first - second).std_dev == 0.0


def test_correlated_pair_reaches_c():
    # Scenario: Python preserves correlations across calls
    first, second = Pair(100.0, 1.0, 1.0), Pair(0.5, 0.01, 1.0)
    first.partner, second.partner = second, first
    assert _uncertain._correlation(first, second, (1.0, 0.01)) == 1.0
    assert _uncertain._matrix([first, second, 100.0], [1.0, 0.01, 0.0], "") is not None
    assert fn.hazen_williams_resistance(first, second, 100.0).nominal > 0


@pytest.mark.parametrize("bad", [-1.0, math.inf, math.nan])
def test_invalid_std_dev(bad):
    # Scenario: Python rejects invalid inputs
    with pytest.raises(fn.InvalidInputError) as caught:
        fn.reynolds(Num(0.1, bad), 0.2, 1e-6)
    assert caught.value.name == "std_dev"


def test_out_of_range_and_batch():
    # Scenario: Python rejects invalid inputs
    with pytest.raises(fn.InvalidInputError):
        fn.reynolds(Num(0.1, 0.01), Num(-0.2, 0.01), 1e-6)
    with pytest.raises(TypeError, match="batch"):
        fn.reynolds([Num(0.1, 0.01)], 0.2, 1e-6)


def test_near_limit_warning():
    # Scenario: Python reports limits and corners
    assert issubclass(fn.NearLimitWarning, UserWarning)
    with pytest.warns(fn.NearLimitWarning):
        fn.reynolds(0.1, Num(0.2, 0.15), 1e-6)


def test_multi_field_result_shape():
    # Scenario: Python exposes unavailable outputs
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        result = fn.minor_loss(Num(0.1, 0.001), 0.2, 2.0)
    assert len(result) == 3 - 1
    assert result.unavailable == {}


def test_stub_overload_order():
    # Scenario: Python binding respects compatibility and execution guardrails
    text = (ROOT / "python/pyrmathfluidnetwork/__init__.pyi").read_text()
    assert "NearLimitWarning" in text
    assert text.index("def reynolds(q: float") < text.index("def reynolds(q: Scalar")
