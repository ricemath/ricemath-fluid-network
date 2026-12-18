# Copyright (c) 2026 Kevin J. Rice
# Every call has a single-precision twin with the suffix _f32.

from collections.abc import Callable, Sequence
from typing import TypeAlias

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
def manning_loss(q: float, length: float, diameter: float, n: float) -> Pair: ...
def minor_loss(q: float, diameter: float, k: float) -> Pair: ...
def pipe_loss(law: object, pipe: object, q: float) -> Pair: ...
def pump_curve_one_point(flow: float, head: float) -> tuple[float, float, float]: ...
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

manning_loss_f32 = manning_loss
minor_loss_f32 = minor_loss
pipe_loss_f32 = pipe_loss
pump_curve_one_point_f32 = pump_curve_one_point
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

def hazen_williams_loss_rhw(
    q: float, length: float, diameter: float, c: float
) -> tuple[float, float]: ...
def darcy_weisbach_loss_cw(
    q: float, length: float, diameter: float, roughness: float, viscosity: float
) -> tuple[float, float]: ...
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
def bulk_decay(c0: float, k: float, time: float) -> float: ...
def wall_rate_first_order(kw: float, kf: float, radius: float) -> float: ...
def node_mix(flows: Sequence[float], concs: Sequence[float]) -> float: ...
def pipe_travel_time(length: float, diameter: float, flow: float) -> float: ...
def pipe_step_outlet_lag(
    c_old: float, c_new: float, k: float, travel_time: float, time: float
) -> float: ...
def tank_cmix_step(
    volume: float, conc: float, c_in: float, inflow: float, outflow: float, dt: float
) -> float: ...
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

bulk_decay_f32 = bulk_decay
hazen_williams_loss_rhw_f32 = hazen_williams_loss_rhw
darcy_weisbach_loss_cw_f32 = darcy_weisbach_loss_cw
sparse_pcg_solve_f32 = sparse_pcg_solve
wall_rate_first_order_f32 = wall_rate_first_order
node_mix_f32 = node_mix
pipe_travel_time_f32 = pipe_travel_time
pipe_step_outlet_lag_f32 = pipe_step_outlet_lag
tank_cmix_step_f32 = tank_cmix_step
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
