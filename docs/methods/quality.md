# Methods: quality

## bulk_decay

Derivation. First-order reaction: dc/dt = -k c. Separate: dc/c = -k dt. Integrate from 0 to t: ln(c/c0) = -k t, so c = c0 exp(-k t). With k < 0 the same equation gives growth. Units: c in mg/L, k in 1/s, t in s. Errors: `InvalidInput` for a value that is not finite; `NoValue` for a result that is not finite.

## wall_rate_first_order

k = 2 kw kf / (r (kw + kf)): kw the wall rate constant (m/s), kf the mass transfer coefficient (m/s), r the pipe radius (m). With kw = kf, k = kf/r. The two rates act in series. No source was read and no derivation is written; gap.

## node_mix

c = sum(flow_i c_i) / sum(flow_i): the flow-weighted mean. Flows in m^3/s, finite and not negative; concentrations in mg/L, same length. A zero total flow or a bad slice gives an error. A definition of the mixing rule.

## pipe_step_outlet_lag

Plug-flow (Lagrangian) outlet concentration after a step at the inlet: water leaves the pipe unchanged except for the decay with rate k during the travel time. The code selects between the old and the new inlet concentration by comparing `time` with the travel time. No source was read; gap.

## pipe_travel_time

t = L A / Q, A = pi d^2/4. Units: L and d in m, Q in m^3/s, t in s. All finite and positive. A definition (volume of the pipe over the flow).

## tank_cmix_step

Derivation. Complete mix: V dc/dt = Qin cin - Qout c with V constant (the volume change is in the code's mass balance). With V constant and Qin = Qout = Q, dc/dt = (Q/V)(cin - c); the solution is c = cin + (c0 - cin) exp(-Q dt/V). For unequal flows the volume V(t) = V0 + (Qin - Qout) t and the same separation of variables gives the exact solution that the code evaluates. Units: mg/L, m^3, m^3/s, s.

## tank_fifo_outflow

The segments (volume, concentration) are ordered from oldest to newest. The outflow of `out_volume` takes whole segments from the oldest on, and part of the last one. The result is the volume-weighted mean concentration of the volume taken. A definition of the FIFO rule.

## tank_lifo_outflow

As `tank_fifo_outflow` with the segments taken from the newest on. A definition of the LIFO rule.
