"""Per-call native errors, including the detail fields marked as present."""
from ._native import LIB


class FluidNetworkError(Exception):
    """A C status and its caller-owned diagnostic detail."""

    def __init__(self, status: int, detail: object) -> None:
        """Copy all diagnostics before the call storage goes out of scope."""
        self.status, self.kind = status, status & 255
        self.kind_name = LIB.rm_fluidnetwork_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            setattr(self, name, getattr(detail, name) if detail.set & (1 << bit) else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


KINDS = "InvalidInput Singular NoConvergence NoValue Parse NullPointer Panic UnknownError".split()
ERRORS = [type(name, (FluidNetworkError, parent), {"__doc__": f"Native {name} error."})
          for name, parent in zip(KINDS, (ValueError, ArithmeticError, ArithmeticError,
                                         ArithmeticError, ValueError, ValueError,
                                         RuntimeError, RuntimeError), strict=True)]
globals().update(zip(KINDS, ERRORS, strict=True))


def check(code: int, detail: object) -> None:
    """Raise the exception for a failed call; preserve the complete status."""
    if code:
        raise ERRORS[(code & 255) - 1](code, detail)
