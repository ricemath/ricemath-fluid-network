# Copyright (c) 2026 Kevin J. Rice
"""Table-driven public calls; caller lists are copied back only after success."""

import ctypes as ct
import enum
import inspect
from collections.abc import Callable, Sequence
from contextlib import suppress
from dataclasses import make_dataclass
from typing import Any

from ._errors import Dynamic, check
from ._native import LIB, PROTOTYPES, TYPES, ctype
from ._uncertain import PROPAGATED, has_uncertain_batch, is_uncertain, propagate

FlowUnits = enum.IntEnum("FlowUnits", "CFS GPM MGD IMGD AFD LPS LPM MLD CMH CMD", start=0)
HeadlossFormula = enum.IntEnum(
    "HeadlossFormula",
    "HazenWilliams DarcyWeisbach ChezyManning",
    start=0,
)
RESULTS = {
    name: make_dataclass(name, [(f, type(k().value)) for f, k in TYPES[name]._fields_], frozen=True)
    for name in ("InpCounts", "InpOptions", "Stats")
}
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
hazen_williams_loss_rhw q length diameter c
darcy_weisbach_loss_cw q length diameter roughness viscosity
sparse_pcg_solve row_ptr col val b x work tol max_iter
work_len junctions pipes
check_slices net work heads flows
ldlt_solve a b
gga_solve net loss options work heads flows
inp_counts text
inp_read text tables
flow_unit_factor units
manning_loss q length diameter n
minor_loss q diameter k
pipe_loss law pipe q
pump_curve_one_point flow head
pump_curve_three_points points
pump_gain curve speed q
pump_flow_at_head curve speed head
tank_area tank
tank_volume tank level
tank_step tank level inflow dt
pattern_factor factors step time
curve_tank_volume curve level
curve_tank_level curve volume
tank_fill_time tank level inflow
curve_tank_fill_time curve level inflow
curve_tank_step curve level inflow dt
eps_run model options buffers results
eps_run_curve_euler model curves options buffers results
eps_run_curve_trap model curves options buffers results
bulk_decay c0 k time
wall_rate_first_order kw kf radius
node_mix flows concs
pipe_travel_time length diameter flow
pipe_step_outlet_lag c_old c_new k travel_time time
tank_cmix_step volume conc c_in inflow outflow dt
tank_fifo_outflow volumes concs out_volume
tank_lifo_outflow volumes concs out_volume
tank_event_time_lin tank level target inflow
curve_tank_event_time_lin curve level target inflow
event_step dt event has_event
"""
PAIRED = {"node_mix", "tank_fifo_outflow", "tank_lifo_outflow"}


def _callback(loss: Callable[..., Any], failures: list[BaseException], suffix: str) -> Dynamic:
    def callback(index: int, q: float, out: Dynamic, context: Dynamic) -> None:
        del context
        with suppress(BaseException):
            try:
                out[0], out[1] = loss(index, q)
            except BaseException as error:
                failures.append(error)
                out[0] = out[1] = float("nan")
                raise

    return TYPES["callback" + suffix](callback)


def _inputs(parameter: str, value: Dynamic, state: tuple[Any, ...]) -> bool:
    """Append read-only number lists: a pump curve, points or pairs of a tank curve."""
    suffix, values, name = state[0], state[1], state[4]
    number: Any = ctype("d", suffix)
    if parameter in {"factors", "curve"} and (parameter == "factors" or name.startswith("curve_")):
        kind: Any = number if parameter == "factors" else number * 2
        values.extend(((kind * len(value))(*value), len(value)))
    elif parameter in {"curve", "points"}:
        values.append(((number * 2) * 3)(*value) if parameter == "points" else (number * 3)(*value))
    else:
        return False
    return True


def _argument(parameter: str, value: Dynamic, state: tuple[Any, ...]) -> None:
    suffix, values, buffers, failures = state[:4]
    if state[4] in PAIRED and parameter in {"flows", "concs", "volumes"}:
        # Two read-only lists of one length; the length follows the second list.
        paired: Any = ctype("d", suffix)
        values.append((paired * len(value))(*value))
        if parameter == "concs":
            values.append(len(value))
        return
    if _inputs(parameter, value, state):
        return
    if parameter in {"a", "b", "work", "heads", "flows"}:
        array = (ctype("d", suffix) * len(value))(*value)
        buffers.append((value, array))
        values.extend((array, len(value)))
    elif parameter == "text":
        array = (ct.c_uint8 * len(value.encode())).from_buffer_copy(value.encode())
        values.extend((array, len(array)))
    elif parameter == "loss":
        values.extend((_callback(value, failures, suffix), None))
    else:
        values.append(value)


def _pcg_arguments(bound: Dynamic, suffix: str, values: list[Any], buffers: list[Any]) -> None:
    """Lay out the C order of the sparse solve: index and value arrays with their lengths."""
    number: Any = ctype("d", suffix)
    row_ptr = (ct.c_size_t * len(bound["row_ptr"]))(*bound["row_ptr"])
    col = (ct.c_size_t * len(bound["col"]))(*bound["col"])
    val = (number * len(bound["val"]))(*bound["val"])
    rhs = (number * len(bound["b"]))(*bound["b"])
    x = (number * len(bound["x"]))(*bound["x"])
    work = (number * len(bound["work"]))(*bound["work"])
    buffers.extend(((bound["x"], x), (bound["work"], work)))
    values.extend((row_ptr, len(row_ptr), col, val, len(col), rhs, len(rhs), x, work, len(work)))
    values.extend((bound["tol"], bound["max_iter"]))


def _result(name: str, output: Dynamic) -> Dynamic:
    if not isinstance(output, ct.Structure):
        return tuple(output) if isinstance(output, ct.Array) else getattr(output, "value", None)
    result_name = {"inp_counts": "InpCounts", "inp_read": "InpOptions"}.get(name, "Stats")
    fields = [getattr(output, field) for field, *_ in output._fields_]
    if name == "inp_read":
        fields = [FlowUnits(fields[0]), HeadlossFormula(fields[1])]
    return RESULTS[result_name](*fields)


def _collect(name: str, bound: Dynamic, state: Dynamic) -> None:
    suffix, values, buffers, failures = state
    if name == "sparse_pcg_solve":
        _pcg_arguments(bound, suffix, values, buffers)
        return
    for parameter, value in bound.items():
        _argument(parameter, value, (suffix, values, buffers, failures, name))


def factory(name: str, parameters: Sequence[str], suffix: str) -> Callable[..., Any]:
    """Build one typed native call with the corresponding Rust signature."""
    kind = inspect.Parameter.POSITIONAL_OR_KEYWORD
    signature = inspect.Signature([inspect.Parameter(p, kind) for p in parameters])
    native_name = name + suffix
    native: Any = getattr(LIB, "rm_fluidnetwork_" + native_name)
    kinds = PROTOTYPES[native_name][1]

    def function(*args: Dynamic, **kwargs: Dynamic) -> Dynamic:
        bound = signature.bind(*args, **kwargs).arguments
        values, buffers, failures = [], [], []
        _collect(name, bound, (suffix, values, buffers, failures))
        if name == "ldlt_solve":
            scratch = (ct.c_uint8 * (16 * (len(bound["a"]) + len(bound["b"])) + 64))()
            values.append(TYPES["Slice_u8"](scratch, len(scratch)))
        returns_nothing = {
            "ldlt_solve",
            "check_slices",
            "eps_run",
            "eps_run_curve_euler",
            "eps_run_curve_trap",
        }
        output = kinds[-2]._type_() if name not in returns_nothing else None
        if output is not None:
            values.append(ct.byref(output))
        detail = TYPES["FluidnetworkErrorDetail"]()
        try:
            status = native(*values, ct.byref(detail))
        except ct.ArgumentError:
            # Numeric dispatch failed: only now look for uncertain inputs.
            if name in PROPAGATED and any(
                is_uncertain(v) or has_uncertain_batch(v) for v in args + tuple(kwargs.values())
            ):
                return propagate(name, suffix, parameters, list(bound.values()))
            raise
        if failures:
            raise failures[0]
        check(status, detail)
        if "tables" in bound:
            # Retain the allocation backing the borrowed ID pointers.
            vars(bound["tables"])["text_owner"] = values[0]
        for original, array in buffers:
            if name != "check_slices":
                original[:] = array[:]
        return _result(name, output)

    function.__name__, function.__doc__ = (
        native_name,
        f"Call {name} with caller-owned buffers.",
    )
    function.__signature__ = signature
    return function


FUNCTIONS = {
    row.split()[0] + suffix: factory(row.split()[0], row.split()[1:], suffix)
    for row in PARAMETERS.strip().splitlines()
    for suffix in ("", "_f32")
}
