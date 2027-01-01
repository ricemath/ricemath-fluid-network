# Methods: tank_event

Symbols: h the level, target the level at the event (both in m), V the volume in m^3, q the net inflow in m^3/s, dt the step in s.

## tank_event_time_lin

Derivation. With a constant net inflow q the volume follows V(t) = V(h) + q t (mass balance dV/dt = q). The event is V(t) = V(target), so t = (V(target) - V(h)) / q. Steps: both volumes from `tank_volume` (this checks the tank and both levels); then the shared routine: check q finite; return `None` when q = 0 or when the gap and q have opposite signs (flow away from the target); else t = gap / q with a finite check. A target equal to the level gives `Some(0)`. Errors: `InvalidInput`, `NoValue`.

## curve_tank_event_time_lin

Derivation. The same as `tank_event_time_lin`, with the two volumes from `curve_tank_volume`. Same routine, same `None` rule and errors.

## event_step

Calculates the step to use: the event time when it is earlier than dt, else dt. Steps: check dt finite and > 0; if the event is `Some(time)` and time < dt return time, else dt. A definition (the minimum of two times; no event gives dt). Errors: `InvalidInput` for dt.

## tank_event_time_lin_u

Uses the defining formula of `tank_event_time_lin` with independent measured inputs. The nominal value is obtained from the native plain call before propagation and retained without arithmetic changes. Every real record field is measured; discrete fields remain exact. In f32, the nominal call uses f32 while propagation uses f64 and rounds the standard deviation once.

For a differentiable function, its first-order expansion is dy = sum(g_i dx_i). Independence gives var(y) = sum((g_i s_i)^2). The implementation evaluates one input at a time, accumulating the standard deviation with hypot. Slopes use Richardson central differences with step h = 0.001 max(abs(x), s), up to eight widths divided by four. Second-order left and right slopes and the two widths must agree within the supplied curvature and rounding tolerances. Domain edges use a one-sided estimate; a corner, jump or nonfinite slope returns NoOutput. Exact inputs are not varied. A two-standard-deviation excursion outside the domain yields a NearLimit warning. The original nominal error remains Plain. No allocation or correlations are introduced.

Validation: `tests/uncertain_rest.rs` compares uncertainties to analytic derivatives, retains native result bits, and checks domains and corners. The slope unit tests cover smooth functions, one-sided domains, corners, steps and infinite slopes. This is a derivation from the first-order expansion and independent variances; no outside source was read.

## event_step_u

Uses the defining formula of `event_step` with independent measured inputs. The nominal value is obtained from the native plain call before propagation and retained without arithmetic changes. Every real record field is measured; discrete fields remain exact. In f32, the nominal call uses f32 while propagation uses f64 and rounds the standard deviation once.

For a differentiable function, its first-order expansion is dy = sum(g_i dx_i). Independence gives var(y) = sum((g_i s_i)^2). The implementation evaluates one input at a time, accumulating the standard deviation with hypot. Slopes use Richardson central differences with step h = 0.001 max(abs(x), s), up to eight widths divided by four. Second-order left and right slopes and the two widths must agree within the supplied curvature and rounding tolerances. Domain edges use a one-sided estimate; a corner, jump or nonfinite slope returns NoOutput. Exact inputs are not varied. A two-standard-deviation excursion outside the domain yields a NearLimit warning. The original nominal error remains Plain. No allocation or correlations are introduced.

Validation: `tests/uncertain_rest.rs` compares uncertainties to analytic derivatives, retains native result bits, and checks domains and corners. The slope unit tests cover smooth functions, one-sided domains, corners, steps and infinite slopes. This is a derivation from the first-order expansion and independent variances; no outside source was read.
