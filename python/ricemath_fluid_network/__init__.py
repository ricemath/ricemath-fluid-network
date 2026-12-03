"""Pure Python ctypes bindings for the fluid-network C library."""
from . import _errors, _functions
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_fluidnetwork_version().decode()
__all__ = ["__version__", "LibraryNotFoundError", "FluidNetworkError", "Stats", "InpCounts", "InpOptions", "FlowUnits", "HeadlossFormula", *_errors.KINDS, *_functions.FUNCTIONS]
globals().update({name: getattr(_errors, name) for name in ["FluidNetworkError", *_errors.KINDS]})
globals().update({name: getattr(_functions, name) for name in ["Stats", "InpCounts", "InpOptions", "FlowUnits", "HeadlossFormula"]})
globals().update(_functions.FUNCTIONS)
