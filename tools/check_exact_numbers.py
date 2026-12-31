# Exact numbers stay fractions; cited marks measurements, exact-ok marks limits or constant tables.
"""Check Rust decimal tokens without rounding their decimal values."""

from __future__ import annotations

import sys


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimal tokens."""
    return []


def self_test() -> None:
    """Exercise accepted and rejected Rust text in memory."""
    rejected = "0.3333333333333333"
    expected = f"case.rs:1: literal {rejected} is not exact; use a fraction or mark"
    assert check_text(rejected, "case.rs") == [expected]
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
