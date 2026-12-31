# Copyright (c) 2026 Kevin J. Rice
"""Executable checks, invoked by the Rust number forms integration test."""

import sys
from fractions import Fraction
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import pyrmathfluidnetwork as api

assert hasattr(api, "reynolds_ratio"), "missing generated ratio form"
assert isinstance(api.reynolds(1, 2, 1), Fraction)
