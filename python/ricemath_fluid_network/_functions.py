"""Table-driven public calls; caller lists are copied back only after success."""

import ctypes as C
import enum
import inspect
from collections.abc import Callable
from dataclasses import make_dataclass

from ._errors import check
from ._native import LIB, PROTOTYPES, TYPES, ctype

FlowUnits = enum.IntEnum("FlowUnits", "CFS GPM MGD IMGD AFD LPS LPM MLD CMH CMD", start=0)
HeadlossFormula = enum.IntEnum("HeadlossFormula", "HazenWilliams DarcyWeisbach ChezyManning", start=0)
RESULTS = {name: make_dataclass(name, [(field, int if kind is C.c_size_t else float)
           for field, kind in TYPES[name]._fields_], frozen=True)
           for name in ("InpCounts", "InpOptions", "Stats")}
PARAMETERS = """
emitter_flow coefficient exponent pressure
pressure_demand required p_min p_required pressure exponent
reynolds q diameter viscosity
darcy_friction_factor re rel_roughness
darcy_weisbach_loss q length diameter roughness viscosity
colebrook_friction_factor re rel_roughness
churchill_friction_factor re rel_roughness
haaland_friction_factor re rel_roughness
hazen_williams_resistance length diameter c
hazen_williams_loss q length diameter c
work_len junctions pipes
check_slices net work heads flows
ldlt_solve a b
gga_solve net loss options work heads flows
inp_counts text
inp_read text tables
flow_unit_factor units
"""


def factory(name: str, parameters: list[str], suffix: str) -> Callable:
    """Build one typed native call with the corresponding Rust signature."""
    signature = inspect.Signature([inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD)
                                  for p in parameters])
    native_name = name + suffix
    native = getattr(LIB, "rm_fluidnetwork_" + native_name)
    kinds = PROTOTYPES[native_name][1]

    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        values, buffers, failures = [], [], []

        def callback(index: int, q: float, out: object, context: object) -> None:
            del context
            try:
                out[0], out[1] = bound["loss"](index, q)
            except BaseException as error:
                failures.append(error)
                out[0] = out[1] = float("nan")

        for parameter, value in bound.items():
            if parameter in {"a", "b", "work", "heads", "flows"}:
                array = (ctype("d", suffix) * len(value))(*value)
                buffers.append((value, array))
                values.extend((array, len(value)))
            elif parameter == "text":
                # inp_read IDs borrow this storage; retain it on the callers
