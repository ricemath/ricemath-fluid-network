# Copyright (c) 2026 Kevin J. Rice
"""Fluid network mechanics via the stateless C library (Python 3.10 and newer)."""

from ._errors import ERRORS
from ._errors import FluidNetworkError as FluidNetworkError
from ._functions import FUNCTIONS
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

InvalidInputError = ERRORS[0]

__version__ = LIB.rm_fluidnetwork_version().decode()
globals().update(FUNCTIONS)
globals().update({error.__name__: error for error in ERRORS})
__all__ = (
    ["FluidNetworkError", "LibraryNotFoundError", "__version__"]
    + [error.__name__ for error in ERRORS]
    + list(FUNCTIONS)
)
