# Copyright (c) 2026 Kevin J. Rice
"""Print the same calls, formats and error detail as the C example."""

import sys

import ricemath_fluid_network as api

pair = api.hazen_williams_loss(0.05, 100.0, 0.2, 130.0)
assert isinstance(pair, tuple)
loss, slope = pair
sys.stdout.write(f"hazen_williams_loss: code 0 loss {loss:.15g} slope {slope:.15g}\n")
value = api.reynolds(0.05, 0.2, 1.0e-6)
sys.stdout.write(f"reynolds: code 0 value {value:.15g}\n")
pair = api.emitter_flow(0.5, 0.5, 20.0)
assert isinstance(pair, tuple)
flow, slope = pair
sys.stdout.write(f"emitter_flow: code 0 flow {flow:.15g} slope {slope:.15g}\n")
curve = api.pump_curve_one_point(0.1, 50.0)
sys.stdout.write(f"pump_curve_one_point: code 0 a {curve[0]:.15g}\n")
value = api.reynolds_f32(0.05, 0.2, 1.0e-6)
sys.stdout.write(f"reynolds_f32: code 0 value {value:.6g}\n")
try:
    api.reynolds(0.05, -0.2, 1.0e-6)
except api.FluidNetworkError as error:
    detail = vars(error)
    sys.stdout.write(
        f"failed call: code {error.status} kind {detail['kind']} "
        f"name {detail['kind_name']} position {error.position}\n"
    )
    sys.stdout.write(f"detail: field {error.name} reason {error.reason}\n")
