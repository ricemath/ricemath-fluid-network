# Copyright (c) 2026 Kevin J. Rice
"""Exceptions retain the complete detail of one native call."""

from ._native import LIB


class FluidNetworkError(Exception):
    """A native failure with its status, argument position and marked numbers."""

    def __init__(self, status: int, detail: object) -> None:
        """Copy detail immediately so subsequent calls cannot alter this error."""
        self.status, self.kind = status, LIB.rm_fluidnetwork_error_kind(status)
        self.kind_name = LIB.rm_fluidnetwork_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= (1 << 8) else None
        for bit, name in enumerate(["expected", "found", "index", "expected_value", "found_value"]):
            setattr(self, name, getattr(detail, name) if detail.set & (1 << bit) else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


KINDS = [
    "InvalidInput",
    "Singular",
    "NoConvergence",
    "NoValue",
    "Parse",
    "NullPointer",
    "Panic",
    "UnknownError",
]
ERRORS = [
    type(name + "Error", (FluidNetworkError, base), {"__module__": __name__})
    for name, base in zip(
        KINDS,
        (
            ValueError,
            ArithmeticError,
            ArithmeticError,
            ArithmeticError,
            ValueError,
            ValueError,
            RuntimeError,
            RuntimeError,
        ),
        strict=True,
    )
]
globals().update({error.__name__: error for error in ERRORS})


def check(code: int, detail: object) -> None:
    """Raise the matching exception for a nonzero native status.

    Raises:
        FluidNetworkError: The C library returned a failure.

    """
    if code:
        raise ERRORS[(code & 255) - 1 if 1 <= (code & 255) <= len(ERRORS) else -1](code, detail)
