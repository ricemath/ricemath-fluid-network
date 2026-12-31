# Copyright (c) 2026 Kevin J. Rice
"""Fluid network mechanics via the stateless C library (Python 3.10 and newer)."""

# Export bindings generated from _errors.ERRORS and _functions.PARAMETERS.
import importlib

from ._controls import CONTROLS
from ._errors import ERRORS
from ._errors import FluidNetworkError as FluidNetworkError
from ._functions import FUNCTIONS
from ._inp_sections import FUNCTIONS as _INP
from ._inp_sections import InpPump, InpTimes, InpValve, ValveKind
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError
from ._uncertain import NearLimitWarning as NearLimitWarning
from ._uncertain import UncertainResult as UncertainResult

__version__ = LIB.rm_fluidnetwork_version().decode()

controls_apply_time = CONTROLS["controls_apply_time"]
controls_apply_time_f32 = CONTROLS["controls_apply_time_f32"]
controls_apply_pressure = CONTROLS["controls_apply_pressure"]
controls_apply_pressure_f32 = CONTROLS["controls_apply_pressure_f32"]
controls_apply_rules = CONTROLS["controls_apply_rules"]
controls_apply_rules_f32 = CONTROLS["controls_apply_rules_f32"]
InvalidInputError = ERRORS[0]
SingularError = ERRORS[1]
NoConvergenceError = ERRORS[2]
NoValueError = ERRORS[3]
ParseError = ERRORS[4]
NullPointerError = ERRORS[5]
PanicError = ERRORS[6]
UnknownErrorError = ERRORS[7]
emitter_flow = FUNCTIONS["emitter_flow"]
emitter_flow_f32 = FUNCTIONS["emitter_flow_f32"]
pressure_demand = FUNCTIONS["pressure_demand"]
pressure_demand_f32 = FUNCTIONS["pressure_demand_f32"]
reynolds = FUNCTIONS["reynolds"]
reynolds_f32 = FUNCTIONS["reynolds_f32"]
darcy_friction_factor = FUNCTIONS["darcy_friction_factor"]
darcy_friction_factor_f32 = FUNCTIONS["darcy_friction_factor_f32"]
darcy_weisbach_loss = FUNCTIONS["darcy_weisbach_loss"]
darcy_weisbach_loss_f32 = FUNCTIONS["darcy_weisbach_loss_f32"]
colebrook_friction_factor = FUNCTIONS["colebrook_friction_factor"]
colebrook_friction_factor_f32 = FUNCTIONS["colebrook_friction_factor_f32"]
churchill_friction_factor = FUNCTIONS["churchill_friction_factor"]
churchill_friction_factor_f32 = FUNCTIONS["churchill_friction_factor_f32"]
haaland_friction_factor = FUNCTIONS["haaland_friction_factor"]
haaland_friction_factor_f32 = FUNCTIONS["haaland_friction_factor_f32"]
hazen_williams_resistance = FUNCTIONS["hazen_williams_resistance"]
hazen_williams_resistance_f32 = FUNCTIONS["hazen_williams_resistance_f32"]
hazen_williams_loss = FUNCTIONS["hazen_williams_loss"]
hazen_williams_loss_f32 = FUNCTIONS["hazen_williams_loss_f32"]
work_len = FUNCTIONS["work_len"]
work_len_f32 = FUNCTIONS["work_len_f32"]
check_slices = FUNCTIONS["check_slices"]
check_slices_f32 = FUNCTIONS["check_slices_f32"]
ldlt_solve = FUNCTIONS["ldlt_solve"]
ldlt_solve_f32 = FUNCTIONS["ldlt_solve_f32"]
gga_solve = FUNCTIONS["gga_solve"]
gga_solve_f32 = FUNCTIONS["gga_solve_f32"]
inp_counts = FUNCTIONS["inp_counts"]
inp_counts_f32 = FUNCTIONS["inp_counts_f32"]
inp_read = FUNCTIONS["inp_read"]
inp_read_f32 = FUNCTIONS["inp_read_f32"]

inp_pattern_read = _INP["inp_pattern_read"]
inp_pattern_read_f32 = _INP["inp_pattern_read_f32"]
inp_curve_read = _INP["inp_curve_read"]
inp_curve_read_f32 = _INP["inp_curve_read_f32"]
inp_pump_read = _INP["inp_pump_read"]
inp_pump_read_f32 = _INP["inp_pump_read_f32"]
inp_valve_read = _INP["inp_valve_read"]
inp_valve_read_f32 = _INP["inp_valve_read_f32"]
inp_times_read = _INP["inp_times_read"]
inp_times_read_f32 = _INP["inp_times_read_f32"]
inp_length_factor = _INP["inp_length_factor"]
inp_length_factor_f32 = _INP["inp_length_factor_f32"]
inp_diameter_factor = _INP["inp_diameter_factor"]
inp_diameter_factor_f32 = _INP["inp_diameter_factor_f32"]
inp_convert_si = _INP["inp_convert_si"]
inp_convert_si_f32 = _INP["inp_convert_si_f32"]
inp_write = _INP["inp_write"]
inp_write_f32 = _INP["inp_write_f32"]
flow_unit_factor = FUNCTIONS["flow_unit_factor"]
flow_unit_factor_f32 = FUNCTIONS["flow_unit_factor_f32"]
manning_loss = FUNCTIONS["manning_loss"]
manning_loss_f32 = FUNCTIONS["manning_loss_f32"]
minor_loss = FUNCTIONS["minor_loss"]
minor_loss_f32 = FUNCTIONS["minor_loss_f32"]
pipe_loss = FUNCTIONS["pipe_loss"]
pipe_loss_f32 = FUNCTIONS["pipe_loss_f32"]
pump_curve_one_point = FUNCTIONS["pump_curve_one_point"]
pump_curve_one_point_f32 = FUNCTIONS["pump_curve_one_point_f32"]
pump_curve_three_points = FUNCTIONS["pump_curve_three_points"]
pump_curve_three_points_f32 = FUNCTIONS["pump_curve_three_points_f32"]
pump_gain = FUNCTIONS["pump_gain"]
pump_gain_f32 = FUNCTIONS["pump_gain_f32"]
pump_flow_at_head = FUNCTIONS["pump_flow_at_head"]
pump_flow_at_head_f32 = FUNCTIONS["pump_flow_at_head_f32"]
tank_area = FUNCTIONS["tank_area"]
tank_area_f32 = FUNCTIONS["tank_area_f32"]
tank_volume = FUNCTIONS["tank_volume"]
tank_volume_f32 = FUNCTIONS["tank_volume_f32"]
tank_step = FUNCTIONS["tank_step"]
tank_step_f32 = FUNCTIONS["tank_step_f32"]
pattern_factor = FUNCTIONS["pattern_factor"]
pattern_factor_f32 = FUNCTIONS["pattern_factor_f32"]
curve_tank_volume = FUNCTIONS["curve_tank_volume"]
curve_tank_volume_f32 = FUNCTIONS["curve_tank_volume_f32"]
curve_tank_level = FUNCTIONS["curve_tank_level"]
curve_tank_level_f32 = FUNCTIONS["curve_tank_level_f32"]
tank_fill_time = FUNCTIONS["tank_fill_time"]
tank_fill_time_f32 = FUNCTIONS["tank_fill_time_f32"]
curve_tank_fill_time = FUNCTIONS["curve_tank_fill_time"]
curve_tank_fill_time_f32 = FUNCTIONS["curve_tank_fill_time_f32"]
curve_tank_step = FUNCTIONS["curve_tank_step"]
curve_tank_step_f32 = FUNCTIONS["curve_tank_step_f32"]
eps_run = FUNCTIONS["eps_run"]
eps_run_f32 = FUNCTIONS["eps_run_f32"]
eps_run_curve_euler = FUNCTIONS["eps_run_curve_euler"]
eps_run_curve_euler_f32 = FUNCTIONS["eps_run_curve_euler_f32"]
eps_run_curve_trap = FUNCTIONS["eps_run_curve_trap"]
eps_run_curve_trap_f32 = FUNCTIONS["eps_run_curve_trap_f32"]
bulk_decay = FUNCTIONS["bulk_decay"]
bulk_decay_f32 = FUNCTIONS["bulk_decay_f32"]
wall_rate_first_order = FUNCTIONS["wall_rate_first_order"]
wall_rate_first_order_f32 = FUNCTIONS["wall_rate_first_order_f32"]
node_mix = FUNCTIONS["node_mix"]
node_mix_f32 = FUNCTIONS["node_mix_f32"]
pipe_travel_time = FUNCTIONS["pipe_travel_time"]
pipe_travel_time_f32 = FUNCTIONS["pipe_travel_time_f32"]
pipe_step_outlet_lag = FUNCTIONS["pipe_step_outlet_lag"]
pipe_step_outlet_lag_f32 = FUNCTIONS["pipe_step_outlet_lag_f32"]
tank_cmix_step = FUNCTIONS["tank_cmix_step"]
tank_cmix_step_f32 = FUNCTIONS["tank_cmix_step_f32"]
tank_fifo_outflow = FUNCTIONS["tank_fifo_outflow"]
tank_fifo_outflow_f32 = FUNCTIONS["tank_fifo_outflow_f32"]
tank_lifo_outflow = FUNCTIONS["tank_lifo_outflow"]
tank_lifo_outflow_f32 = FUNCTIONS["tank_lifo_outflow_f32"]
tank_event_time_lin = FUNCTIONS["tank_event_time_lin"]
tank_event_time_lin_f32 = FUNCTIONS["tank_event_time_lin_f32"]
curve_tank_event_time_lin = FUNCTIONS["curve_tank_event_time_lin"]
curve_tank_event_time_lin_f32 = FUNCTIONS["curve_tank_event_time_lin_f32"]
event_step = FUNCTIONS["event_step"]
event_step_f32 = FUNCTIONS["event_step_f32"]
hazen_williams_loss_rhw = FUNCTIONS["hazen_williams_loss_rhw"]
hazen_williams_loss_rhw_f32 = FUNCTIONS["hazen_williams_loss_rhw_f32"]
darcy_weisbach_loss_cw = FUNCTIONS["darcy_weisbach_loss_cw"]
darcy_weisbach_loss_cw_f32 = FUNCTIONS["darcy_weisbach_loss_cw_f32"]
sparse_pcg_solve = FUNCTIONS["sparse_pcg_solve"]
sparse_pcg_solve_f32 = FUNCTIONS["sparse_pcg_solve_f32"]

# Use the pyo3 module when it is present and binds every public function and error class;
# otherwise keep the ctypes layer, so that functions and error classes come from one layer.
try:
    _native_pyo3 = importlib.import_module("._native_pyo3", __name__)
except ImportError:
    _native_pyo3 = None
_SWITCHED = [*(error.__name__ for error in ERRORS), "FluidNetworkError", *FUNCTIONS]
if _native_pyo3 is not None and all(hasattr(_native_pyo3, name) for name in _SWITCHED):
    globals().update({name: getattr(_native_pyo3, name) for name in _SWITCHED})

__all__ = [
    "FluidNetworkError",
    "InpPump",
    "InpTimes",
    "InpValve",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "ParseError",
    "SingularError",
    "UnknownErrorError",
    "ValveKind",
    "__version__",
    "bulk_decay",
    "bulk_decay_f32",
    "check_slices",
    "check_slices_f32",
    "churchill_friction_factor",
    "churchill_friction_factor_f32",
    "colebrook_friction_factor",
    "colebrook_friction_factor_f32",
    "controls_apply_pressure",
    "controls_apply_pressure_f32",
    "controls_apply_rules",
    "controls_apply_rules_f32",
    "controls_apply_time",
    "controls_apply_time_f32",
    "curve_tank_event_time_lin",
    "curve_tank_event_time_lin_f32",
    "curve_tank_fill_time",
    "curve_tank_fill_time_f32",
    "curve_tank_level",
    "curve_tank_level_f32",
    "curve_tank_step",
    "curve_tank_step_f32",
    "curve_tank_volume",
    "curve_tank_volume_f32",
    "darcy_friction_factor",
    "darcy_friction_factor_f32",
    "darcy_weisbach_loss",
    "darcy_weisbach_loss_cw",
    "darcy_weisbach_loss_cw_f32",
    "darcy_weisbach_loss_f32",
    "emitter_flow",
    "emitter_flow_f32",
    "eps_run",
    "eps_run_curve_euler",
    "eps_run_curve_euler_f32",
    "eps_run_curve_trap",
    "eps_run_curve_trap_f32",
    "eps_run_f32",
    "event_step",
    "event_step_f32",
    "flow_unit_factor",
    "flow_unit_factor_f32",
    "gga_solve",
    "gga_solve_f32",
    "haaland_friction_factor",
    "haaland_friction_factor_f32",
    "hazen_williams_loss",
    "hazen_williams_loss_f32",
    "hazen_williams_loss_rhw",
    "hazen_williams_loss_rhw_f32",
    "hazen_williams_resistance",
    "hazen_williams_resistance_f32",
    "inp_convert_si",
    "inp_convert_si_f32",
    "inp_counts",
    "inp_counts_f32",
    "inp_curve_read",
    "inp_curve_read_f32",
    "inp_diameter_factor",
    "inp_diameter_factor_f32",
    "inp_length_factor",
    "inp_length_factor_f32",
    "inp_pattern_read",
    "inp_pattern_read_f32",
    "inp_pump_read",
    "inp_pump_read_f32",
    "inp_read",
    "inp_read_f32",
    "inp_times_read",
    "inp_times_read_f32",
    "inp_valve_read",
    "inp_valve_read_f32",
    "inp_write",
    "inp_write_f32",
    "ldlt_solve",
    "ldlt_solve_f32",
    "manning_loss",
    "manning_loss_f32",
    "minor_loss",
    "minor_loss_f32",
    "node_mix",
    "node_mix_f32",
    "pattern_factor",
    "pattern_factor_f32",
    "pipe_loss",
    "pipe_loss_f32",
    "pipe_step_outlet_lag",
    "pipe_step_outlet_lag_f32",
    "pipe_travel_time",
    "pipe_travel_time_f32",
    "pressure_demand",
    "pressure_demand_f32",
    "pump_curve_one_point",
    "pump_curve_one_point_f32",
    "pump_curve_three_points",
    "pump_curve_three_points_f32",
    "pump_flow_at_head",
    "pump_flow_at_head_f32",
    "pump_gain",
    "pump_gain_f32",
    "reynolds",
    "reynolds_f32",
    "sparse_pcg_solve",
    "sparse_pcg_solve_f32",
    "tank_area",
    "tank_area_f32",
    "tank_cmix_step",
    "tank_cmix_step_f32",
    "tank_event_time_lin",
    "tank_event_time_lin_f32",
    "tank_fifo_outflow",
    "tank_fifo_outflow_f32",
    "tank_fill_time",
    "tank_fill_time_f32",
    "tank_lifo_outflow",
    "tank_lifo_outflow_f32",
    "tank_step",
    "tank_step_f32",
    "tank_volume",
    "tank_volume_f32",
    "wall_rate_first_order",
    "wall_rate_first_order_f32",
    "work_len",
    "work_len_f32",
]

# Wrap the chosen backend once; float-only calls retain its bit patterns.
from ._number_forms import install as _install_number_forms

_install_number_forms(globals())

# number-forms:exports:start
bulk_decay_i64 = globals()["bulk_decay_i64"]
bulk_decay_ratio = globals()["bulk_decay_ratio"]
churchill_friction_factor_i64 = globals()["churchill_friction_factor_i64"]
churchill_friction_factor_ratio = globals()["churchill_friction_factor_ratio"]
colebrook_friction_factor_i64 = globals()["colebrook_friction_factor_i64"]
colebrook_friction_factor_ratio = globals()["colebrook_friction_factor_ratio"]
darcy_friction_factor_i64 = globals()["darcy_friction_factor_i64"]
darcy_friction_factor_ratio = globals()["darcy_friction_factor_ratio"]
darcy_weisbach_loss_cw_i64 = globals()["darcy_weisbach_loss_cw_i64"]
darcy_weisbach_loss_cw_ratio = globals()["darcy_weisbach_loss_cw_ratio"]
darcy_weisbach_loss_i64 = globals()["darcy_weisbach_loss_i64"]
darcy_weisbach_loss_ratio = globals()["darcy_weisbach_loss_ratio"]
emitter_flow_i64 = globals()["emitter_flow_i64"]
emitter_flow_ratio = globals()["emitter_flow_ratio"]
haaland_friction_factor_i64 = globals()["haaland_friction_factor_i64"]
haaland_friction_factor_ratio = globals()["haaland_friction_factor_ratio"]
hazen_williams_loss_i64 = globals()["hazen_williams_loss_i64"]
hazen_williams_loss_ratio = globals()["hazen_williams_loss_ratio"]
hazen_williams_loss_rhw_i64 = globals()["hazen_williams_loss_rhw_i64"]
hazen_williams_loss_rhw_ratio = globals()["hazen_williams_loss_rhw_ratio"]
hazen_williams_resistance_i64 = globals()["hazen_williams_resistance_i64"]
hazen_williams_resistance_ratio = globals()["hazen_williams_resistance_ratio"]
manning_loss_i64 = globals()["manning_loss_i64"]
manning_loss_ratio = globals()["manning_loss_ratio"]
minor_loss_i64 = globals()["minor_loss_i64"]
minor_loss_ratio = globals()["minor_loss_ratio"]
pipe_step_outlet_lag_i64 = globals()["pipe_step_outlet_lag_i64"]
pipe_step_outlet_lag_ratio = globals()["pipe_step_outlet_lag_ratio"]
pipe_travel_time_i64 = globals()["pipe_travel_time_i64"]
pipe_travel_time_ratio = globals()["pipe_travel_time_ratio"]
pressure_demand_i64 = globals()["pressure_demand_i64"]
pressure_demand_ratio = globals()["pressure_demand_ratio"]
pump_curve_one_point_i64 = globals()["pump_curve_one_point_i64"]
pump_curve_one_point_ratio = globals()["pump_curve_one_point_ratio"]
reynolds_i64 = globals()["reynolds_i64"]
reynolds_ratio = globals()["reynolds_ratio"]
tank_cmix_step_i64 = globals()["tank_cmix_step_i64"]
tank_cmix_step_ratio = globals()["tank_cmix_step_ratio"]
wall_rate_first_order_i64 = globals()["wall_rate_first_order_i64"]
wall_rate_first_order_ratio = globals()["wall_rate_first_order_ratio"]

__all__.extend([
    "bulk_decay_i64",
    "bulk_decay_ratio",
    "churchill_friction_factor_i64",
    "churchill_friction_factor_ratio",
    "colebrook_friction_factor_i64",
    "colebrook_friction_factor_ratio",
    "darcy_friction_factor_i64",
    "darcy_friction_factor_ratio",
    "darcy_weisbach_loss_cw_i64",
    "darcy_weisbach_loss_cw_ratio",
    "darcy_weisbach_loss_i64",
    "darcy_weisbach_loss_ratio",
    "emitter_flow_i64",
    "emitter_flow_ratio",
    "haaland_friction_factor_i64",
    "haaland_friction_factor_ratio",
    "hazen_williams_loss_i64",
    "hazen_williams_loss_ratio",
    "hazen_williams_loss_rhw_i64",
    "hazen_williams_loss_rhw_ratio",
    "hazen_williams_resistance_i64",
    "hazen_williams_resistance_ratio",
    "manning_loss_i64",
    "manning_loss_ratio",
    "minor_loss_i64",
    "minor_loss_ratio",
    "pipe_step_outlet_lag_i64",
    "pipe_step_outlet_lag_ratio",
    "pipe_travel_time_i64",
    "pipe_travel_time_ratio",
    "pressure_demand_i64",
    "pressure_demand_ratio",
    "pump_curve_one_point_i64",
    "pump_curve_one_point_ratio",
    "reynolds_i64",
    "reynolds_ratio",
    "tank_cmix_step_i64",
    "tank_cmix_step_ratio",
    "wall_rate_first_order_i64",
    "wall_rate_first_order_ratio",
])
# number-forms:exports:end
