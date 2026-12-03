# Copyright (c) 2026 Kevin J. Rice
"""Fluid network mechanics via the stateless C library (Python 3.10 and newer)."""

from ._errors import ERRORS, FluidNetworkError
from ._functions import FUNCTIONS
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_fluidnetwork_version().decode()
__all__ = [*list(FUNCTIONS), "FluidNetworkError", "LibraryNotFoundError", "__version__"]
__all__.extend(error.__name__ for error in ERRORS)
globals().update(FUNCTIONS)
globals().update({error.__name__: error for error in ERRORS})
