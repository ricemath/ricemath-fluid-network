# Copyright (c) 2026 Kevin J. Rice
"""Fluid network mechanics via the stateless C library (Python 3.10 and newer)."""

from ._errors import ERRORS, FluidNetworkError
from ._functions import FUNCTIONS
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_fluidnetwork_version().decode()
__all__ = [
    "FluidNetworkError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "ParseError",
    "SingularError",
    "UnknownErrorError",
    "__version__",
    "check_slices",
    "check_slices_f32",
    "churchill_friction_factor",
    "churchill_friction_factor_f32",
    "colebrook_friction_factor",
    "colebrook_friction_factor_f32",
    "darcy_friction_factor",
    "darcy_friction_factor_f32",
    "darcy_weisbach_loss",
    "darcy_weisbach_loss_f32",
    "emitter_flow",
    "emitter_flow_f32",
    "flow_unit_factor",
    "flow_unit_factor_f32",
    "gga_solve",
    "gga_solve_f32",
    "haaland_friction_factor",
    "haaland_friction_factor_f32",
    "hazen_williams_loss",
    "hazen_williams_loss_f32",
    "hazen_williams_resistance",
    "hazen_williams_resistance_f32",
    "inp_counts",
    "inp_counts_f32",
    "inp_read",
    "inp_read_f32",
    "ldlt_solve",
    "ldlt_solve_f32",
    "pressure_demand",
    "pressure_demand_f32",
    "reynolds",
    "reynolds_f32",
    "work_len",
    "work_len_f32",
]
globals().update(FUNCTIONS)
globals().update({error.__name__: error for error in ERRORS})
