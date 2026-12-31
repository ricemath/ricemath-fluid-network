# Copyright (c) 2026 Kevin J. Rice
# Every call has a single-precision twin with the suffix _f32.

from collections.abc import Callable, Sequence
from typing import Protocol, TypeAlias

__version__: str

class FluidNetworkError(Exception):
    status: int
    name: str
    position: int
    reason: str

class LibraryNotFoundError(OSError): ...
class InvalidInputError(FluidNetworkError): ...
class SingularError(FluidNetworkError): ...
class NoConvergenceError(FluidNetworkError): ...
class NoValueError(FluidNetworkError): ...
class ParseError(FluidNetworkError): ...
class NullPointerError(FluidNetworkError): ...
class PanicError(FluidNetworkError): ...
class UnknownErrorError(FluidNetworkError): ...

Pair: TypeAlias = tuple[float, float]
Curve: TypeAlias = Sequence[Sequence[float]]

# Part 1: the demand, friction and network calls and their _f32 twins.
def __getattr__(name: str) -> Callable[..., object]: ...

# Part 2: manning, minor, law, pump, tank and eps.
def pipe_loss(law: object, pipe: object, q: float) -> Pair: ...
def pump_curve_three_points(points: Curve) -> tuple[float, float, float]: ...
def pump_gain(curve: Sequence[float], speed: float, q: float) -> Pair: ...
def pump_flow_at_head(curve: Sequence[float], speed: float, head: float) -> Pair: ...
def tank_area(tank: object) -> float: ...
def tank_volume(tank: object, level: float) -> float: ...
def tank_step(tank: object, level: float, inflow: float, dt: float) -> float: ...
def pattern_factor(factors: Sequence[float], step: float, time: float) -> float: ...
def curve_tank_volume(curve: Curve, level: float) -> float: ...
def curve_tank_level(curve: Curve, volume: float) -> float: ...
def tank_fill_time(tank: object, level: float, inflow: float) -> float: ...
def curve_tank_fill_time(curve: Curve, level: float, inflow: float) -> float: ...
def curve_tank_step(curve: Curve, level: float, inflow: float, dt: float) -> float: ...
def eps_run(
    model: object, options: object, buffers: object, results: object
) -> None: ...
def eps_run_curve_euler(
    model: object, curves: object, options: object, buffers: object, results: object
) -> None: ...
def eps_run_curve_trap(
    model: object, curves: object, options: object, buffers: object, results: object
) -> None: ...

pipe_loss_f32 = pipe_loss
pump_curve_three_points_f32 = pump_curve_three_points
pump_gain_f32 = pump_gain
pump_flow_at_head_f32 = pump_flow_at_head
tank_area_f32 = tank_area
tank_volume_f32 = tank_volume
tank_step_f32 = tank_step
pattern_factor_f32 = pattern_factor
curve_tank_volume_f32 = curve_tank_volume
curve_tank_level_f32 = curve_tank_level
tank_fill_time_f32 = tank_fill_time
curve_tank_fill_time_f32 = curve_tank_fill_time
curve_tank_step_f32 = curve_tank_step
eps_run_f32 = eps_run
eps_run_curve_euler_f32 = eps_run_curve_euler
eps_run_curve_trap_f32 = eps_run_curve_trap

def sparse_pcg_solve(
    row_ptr: Sequence[int],
    col: Sequence[int],
    val: Sequence[float],
    b: Sequence[float],
    x: list[float],
    work: list[float],
    tol: float,
    max_iter: int,
) -> int: ...
def node_mix(flows: Sequence[float], concs: Sequence[float]) -> float: ...
def tank_fifo_outflow(
    volumes: Sequence[float], concs: Sequence[float], out_volume: float
) -> float: ...
def tank_lifo_outflow(
    volumes: Sequence[float], concs: Sequence[float], out_volume: float
) -> float: ...
def tank_event_time_lin(
    tank: object, level: float, target: float, inflow: float
) -> tuple[float, float]: ...
def curve_tank_event_time_lin(
    curve: Curve, level: float, target: float, inflow: float
) -> tuple[float, float]: ...
def event_step(dt: float, event: float, has_event: int) -> float: ...

sparse_pcg_solve_f32 = sparse_pcg_solve
node_mix_f32 = node_mix
tank_fifo_outflow_f32 = tank_fifo_outflow
tank_lifo_outflow_f32 = tank_lifo_outflow
tank_event_time_lin_f32 = tank_event_time_lin
curve_tank_event_time_lin_f32 = curve_tank_event_time_lin
event_step_f32 = event_step

def controls_apply_time(
    elevations: Sequence[float],
    fixed: Sequence[float],
    simple: Sequence[float],
    rules: Sequence[float],
    previous: float,
    has_previous: int,
    time: float,
    links: Sequence[float],
) -> tuple[bool, list[float]]: ...
def controls_apply_pressure(
    elevations: Sequence[float],
    fixed: Sequence[float],
    simple: Sequence[float],
    rules: Sequence[float],
    heads: Sequence[float],
    links: Sequence[float],
) -> tuple[bool, list[float]]: ...
def controls_apply_rules(
    elevations: Sequence[float],
    fixed: Sequence[float],
    simple: Sequence[float],
    rules: Sequence[float],
    heads: Sequence[float],
    time: float,
    links: Sequence[float],
) -> tuple[bool, list[float]]: ...

controls_apply_time_f32 = controls_apply_time
controls_apply_pressure_f32 = controls_apply_pressure
controls_apply_rules_f32 = controls_apply_rules

class NearLimitWarning(UserWarning): ...
class UncertainResult(tuple[object, ...]):
    unavailable: dict[int, str]

class Measured(Protocol):
    nominal: float
    std_dev: float

Scalar: TypeAlias = float | Measured


from ._number_forms import (
    bulk_decay as bulk_decay,
)
from ._number_forms import (
    bulk_decay_f32 as bulk_decay_f32,
)
from ._number_forms import (
    bulk_decay_i64 as bulk_decay_i64,
)
from ._number_forms import (
    bulk_decay_ratio as bulk_decay_ratio,
)
from ._number_forms import (
    churchill_friction_factor as churchill_friction_factor,
)
from ._number_forms import (
    churchill_friction_factor_f32 as churchill_friction_factor_f32,
)
from ._number_forms import (
    churchill_friction_factor_i64 as churchill_friction_factor_i64,
)
from ._number_forms import (
    churchill_friction_factor_ratio as churchill_friction_factor_ratio,
)
from ._number_forms import (
    colebrook_friction_factor as colebrook_friction_factor,
)
from ._number_forms import (
    colebrook_friction_factor_f32 as colebrook_friction_factor_f32,
)
from ._number_forms import (
    colebrook_friction_factor_i64 as colebrook_friction_factor_i64,
)
from ._number_forms import (
    colebrook_friction_factor_ratio as colebrook_friction_factor_ratio,
)
from ._number_forms import (
    darcy_friction_factor as darcy_friction_factor,
)
from ._number_forms import (
    darcy_friction_factor_f32 as darcy_friction_factor_f32,
)
from ._number_forms import (
    darcy_friction_factor_i64 as darcy_friction_factor_i64,
)
from ._number_forms import (
    darcy_friction_factor_ratio as darcy_friction_factor_ratio,
)
from ._number_forms import (
    darcy_weisbach_loss as darcy_weisbach_loss,
)
from ._number_forms import (
    darcy_weisbach_loss_cw as darcy_weisbach_loss_cw,
)
from ._number_forms import (
    darcy_weisbach_loss_cw_f32 as darcy_weisbach_loss_cw_f32,
)
from ._number_forms import (
    darcy_weisbach_loss_cw_i64 as darcy_weisbach_loss_cw_i64,
)
from ._number_forms import (
    darcy_weisbach_loss_cw_ratio as darcy_weisbach_loss_cw_ratio,
)
from ._number_forms import (
    darcy_weisbach_loss_f32 as darcy_weisbach_loss_f32,
)
from ._number_forms import (
    darcy_weisbach_loss_i64 as darcy_weisbach_loss_i64,
)
from ._number_forms import (
    darcy_weisbach_loss_ratio as darcy_weisbach_loss_ratio,
)
from ._number_forms import (
    emitter_flow as emitter_flow,
)
from ._number_forms import (
    emitter_flow_f32 as emitter_flow_f32,
)
from ._number_forms import (
    emitter_flow_i64 as emitter_flow_i64,
)
from ._number_forms import (
    emitter_flow_ratio as emitter_flow_ratio,
)
from ._number_forms import (
    haaland_friction_factor as haaland_friction_factor,
)
from ._number_forms import (
    haaland_friction_factor_f32 as haaland_friction_factor_f32,
)
from ._number_forms import (
    haaland_friction_factor_i64 as haaland_friction_factor_i64,
)
from ._number_forms import (
    haaland_friction_factor_ratio as haaland_friction_factor_ratio,
)
from ._number_forms import (
    hazen_williams_loss as hazen_williams_loss,
)
from ._number_forms import (
    hazen_williams_loss_f32 as hazen_williams_loss_f32,
)
from ._number_forms import (
    hazen_williams_loss_i64 as hazen_williams_loss_i64,
)
from ._number_forms import (
    hazen_williams_loss_ratio as hazen_williams_loss_ratio,
)
from ._number_forms import (
    hazen_williams_loss_rhw as hazen_williams_loss_rhw,
)
from ._number_forms import (
    hazen_williams_loss_rhw_f32 as hazen_williams_loss_rhw_f32,
)
from ._number_forms import (
    hazen_williams_loss_rhw_i64 as hazen_williams_loss_rhw_i64,
)
from ._number_forms import (
    hazen_williams_loss_rhw_ratio as hazen_williams_loss_rhw_ratio,
)
from ._number_forms import (
    hazen_williams_resistance as hazen_williams_resistance,
)
from ._number_forms import (
    hazen_williams_resistance_f32 as hazen_williams_resistance_f32,
)
from ._number_forms import (
    hazen_williams_resistance_i64 as hazen_williams_resistance_i64,
)
from ._number_forms import (
    hazen_williams_resistance_ratio as hazen_williams_resistance_ratio,
)
from ._number_forms import (
    manning_loss as manning_loss,
)
from ._number_forms import (
    manning_loss_f32 as manning_loss_f32,
)
from ._number_forms import (
    manning_loss_i64 as manning_loss_i64,
)
from ._number_forms import (
    manning_loss_ratio as manning_loss_ratio,
)
from ._number_forms import (
    minor_loss as minor_loss,
)
from ._number_forms import (
    minor_loss_f32 as minor_loss_f32,
)
from ._number_forms import (
    minor_loss_i64 as minor_loss_i64,
)
from ._number_forms import (
    minor_loss_ratio as minor_loss_ratio,
)
from ._number_forms import (
    pipe_step_outlet_lag as pipe_step_outlet_lag,
)
from ._number_forms import (
    pipe_step_outlet_lag_f32 as pipe_step_outlet_lag_f32,
)
from ._number_forms import (
    pipe_step_outlet_lag_i64 as pipe_step_outlet_lag_i64,
)
from ._number_forms import (
    pipe_step_outlet_lag_ratio as pipe_step_outlet_lag_ratio,
)
from ._number_forms import (
    pipe_travel_time as pipe_travel_time,
)
from ._number_forms import (
    pipe_travel_time_f32 as pipe_travel_time_f32,
)
from ._number_forms import (
    pipe_travel_time_i64 as pipe_travel_time_i64,
)
from ._number_forms import (
    pipe_travel_time_ratio as pipe_travel_time_ratio,
)
from ._number_forms import (
    pressure_demand as pressure_demand,
)
from ._number_forms import (
    pressure_demand_f32 as pressure_demand_f32,
)
from ._number_forms import (
    pressure_demand_i64 as pressure_demand_i64,
)
from ._number_forms import (
    pressure_demand_ratio as pressure_demand_ratio,
)
from ._number_forms import (
    pump_curve_one_point as pump_curve_one_point,
)
from ._number_forms import (
    pump_curve_one_point_f32 as pump_curve_one_point_f32,
)
from ._number_forms import (
    pump_curve_one_point_i64 as pump_curve_one_point_i64,
)
from ._number_forms import (
    pump_curve_one_point_ratio as pump_curve_one_point_ratio,
)
from ._number_forms import (
    reynolds as reynolds,
)
from ._number_forms import (
    reynolds_f32 as reynolds_f32,
)
from ._number_forms import (
    reynolds_i64 as reynolds_i64,
)
from ._number_forms import (
    reynolds_ratio as reynolds_ratio,
)
from ._number_forms import (
    tank_cmix_step as tank_cmix_step,
)
from ._number_forms import (
    tank_cmix_step_f32 as tank_cmix_step_f32,
)
from ._number_forms import (
    tank_cmix_step_i64 as tank_cmix_step_i64,
)
from ._number_forms import (
    tank_cmix_step_ratio as tank_cmix_step_ratio,
)
from ._number_forms import (
    wall_rate_first_order as wall_rate_first_order,
)
from ._number_forms import (
    wall_rate_first_order_f32 as wall_rate_first_order_f32,
)
from ._number_forms import (
    wall_rate_first_order_i64 as wall_rate_first_order_i64,
)
from ._number_forms import (
    wall_rate_first_order_ratio as wall_rate_first_order_ratio,
)
