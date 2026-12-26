# Methods: tank_event

Symbols: h the level, target the level at the event (both in m), V the volume in m^3, q the net inflow in m^3/s, dt the step in s.

## tank_event_time_lin

Derivation. With a constant net inflow q the volume follows V(t) = V(h) + q t (mass balance dV/dt = q). The event is V(t) = V(target), so t = (V(target) - V(h)) / q. Steps: both volumes from `tank_volume` (this checks the tank and both levels); then the shared routine: check q finite; return `None` when q = 0 or when the gap and q have opposite signs (flow away from the target); else t = gap / q with a finite check. A target equal to the level gives `Some(0)`. Errors: `InvalidInput`, `NoValue`.

## curve_tank_event_time_lin

Derivation. The same as `tank_event_time_lin`, with the two volumes from `curve_tank_volume`. Same routine, same `None` rule and errors.

## event_step

Calculates the step to use: the event time when it is earlier than dt, else dt. Steps: check dt finite and > 0; if the event is `Some(time)` and time < dt return time, else dt. A definition (the minimum of two times; no event gives dt). Errors: `InvalidInput` for dt.
