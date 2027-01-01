# Methods: tank

Every tank function checks its inputs first and then does the steps below. Symbols: d is the tank diameter in m, A = pi d^2 / 4 is the horizontal area in m^2 (`crate::model::area`), h is a level in m, V a volume in m^3, q the net inflow in m^3/s, dt a step in s.

## tank_area

Calculates A = pi d^2 / 4 (m^2), the area of a circle of diameter d. Steps: `Tank::check` (all fields), then A from the diameter, then the finite check (`NoValue`). Range: finite d > 0 and valid levels. A definition (the area of a circle).

## tank_volume

Calculates V = A h (m^3) for a cylinder of area A and water depth h. Steps: `Tank::check`; check h is finite and in [min_level, max_level]; V = A h; finite check. The depth is measured from the tank bottom; min_level is not subtracted. Errors: `InvalidInput` (tank or level), `NoValue`. A definition (volume of a cylinder).

## tank_step

Derivation. Mass balance of a cylinder with a constant net inflow q over dt: dV/dt = q, and V = A h, so dh = q dt / A. One explicit step gives h_new = h + q dt / A, which is exact for a constant q and a cylinder. The code then clamps h_new to [min_level, max_level]. Steps: `Tank::check`; check level; check q finite; check dt finite and > 0; compute h_new; clamp; finite check. A step past a limit is clamped; the time of the limit is in `tank_event_time_lin`. Errors: `InvalidInput`, `NoValue`.

## pattern_factor

Calculates the factor f[i mod n], with i = floor(time / step) and n the number of factors. Steps: check the factors (nonempty, finite, nonnegative); check step > 0 and time >= 0; i = floor(time / step); the remainder m = i - n floor(i / n) is made with floats; the factor is read at m; a non-finite index or factor gives `NoValue`. Time 0 starts with the first factor and a boundary selects the next. A definition (a repeating step function).

## curve_tank_volume

Derivation. The curve is a list of points (h_k, V_k) with both coordinates strictly increasing. Between two points the volume is the straight line V = V_k + (h - h_k) (V_{k+1} - V_k) / (h_{k+1} - h_k); this passes through both points and has a constant slope. Steps: check the whole curve (at least two points, nonnegative, strictly increasing); check the level finite; find the first point with h_k greater than the level; interpolate with the point before it; the level of the last point gives the last volume; a level outside the curve is `InvalidInput`. Errors: `InvalidInput` (curve first, then level), `NoValue`. The model of a straight line between points is a choice of this crate, not a published rule.

## curve_tank_level

Derivation. The same line as `curve_tank_volume`, solved for the level: h = h_k + (V - V_k) (h_{k+1} - h_k) / (V_{k+1} - V_k). The code uses the same routine with the two coordinates swapped. Range and errors as `curve_tank_volume`, with the volume as the query.

## tank_fill_time

Derivation. For constant q, the volume gap to the limit divided by the rate gives the time: t = |h_end - h| A / |q|, with h_end = max_level when q > 0 and min_level otherwise. Steps: `Tank::check`; check level; check q finite; choose the end; compute the time; finite check. Zero inflow divides by zero and gives `NoValue`. Errors: `InvalidInput`, `NoValue`.

## curve_tank_fill_time

Derivation. As `tank_fill_time`, in volume: t = |V_end - V(h)| / |q|, with V(h) from `curve_tank_volume`, V_end the last volume when q > 0 and the first volume otherwise. Steps: volume at the level (checks the curve and level); check q finite; choose the end; compute; finite check. Zero inflow gives `NoValue`.

## curve_tank_step

Derivation. Mass balance in volume: V_new = V + q dt, clamped to [V_first, V_last], then the level is read back with `curve_tank_level`. For a table tank this is the same explicit step as `tank_step` in the volume coordinate. Steps: V from the level; check q finite; check dt finite and > 0; clamp V_new; convert to a level; finite check. Errors: `InvalidInput`, `NoValue`.

## tank_volume_u

Uses the defining formula of `tank_volume` with independent measured inputs. The nominal value is obtained from the native plain call before propagation and retained without arithmetic changes. Every real record field is measured; discrete fields remain exact. In f32, the nominal call uses f32 while propagation uses f64 and rounds the standard deviation once.

For a differentiable function, its first-order expansion is dy = sum(g_i dx_i). Independence gives var(y) = sum((g_i s_i)^2). The implementation evaluates one input at a time, accumulating the standard deviation with hypot. Slopes use Richardson central differences with step h = 0.001 max(abs(x), s), up to eight widths divided by four. Second-order left and right slopes and the two widths must agree within the supplied curvature and rounding tolerances. Domain edges use a one-sided estimate; a corner, jump or nonfinite slope returns NoOutput. Exact inputs are not varied. A two-standard-deviation excursion outside the domain yields a NearLimit warning. The original nominal error remains Plain. No allocation or correlations are introduced.

Validation: `tests/uncertain_rest.rs` compares uncertainties to analytic derivatives, retains native result bits, and checks domains and corners. The slope unit tests cover smooth functions, one-sided domains, corners, steps and infinite slopes. This is a derivation from the first-order expansion and independent variances; no outside source was read.

## tank_step_u

Uses the defining formula of `tank_step` with independent measured inputs. The nominal value is obtained from the native plain call before propagation and retained without arithmetic changes. Every real record field is measured; discrete fields remain exact. In f32, the nominal call uses f32 while propagation uses f64 and rounds the standard deviation once.

For a differentiable function, its first-order expansion is dy = sum(g_i dx_i). Independence gives var(y) = sum((g_i s_i)^2). The implementation evaluates one input at a time, accumulating the standard deviation with hypot. Slopes use Richardson central differences with step h = 0.001 max(abs(x), s), up to eight widths divided by four. Second-order left and right slopes and the two widths must agree within the supplied curvature and rounding tolerances. Domain edges use a one-sided estimate; a corner, jump or nonfinite slope returns NoOutput. Exact inputs are not varied. A two-standard-deviation excursion outside the domain yields a NearLimit warning. The original nominal error remains Plain. No allocation or correlations are introduced.

Validation: `tests/uncertain_rest.rs` compares uncertainties to analytic derivatives, retains native result bits, and checks domains and corners. The slope unit tests cover smooth functions, one-sided domains, corners, steps and infinite slopes. This is a derivation from the first-order expansion and independent variances; no outside source was read.

## tank_fill_time_u

Uses the defining formula of `tank_fill_time` with independent measured inputs. The nominal value is obtained from the native plain call before propagation and retained without arithmetic changes. Every real record field is measured; discrete fields remain exact. In f32, the nominal call uses f32 while propagation uses f64 and rounds the standard deviation once.

For a differentiable function, its first-order expansion is dy = sum(g_i dx_i). Independence gives var(y) = sum((g_i s_i)^2). The implementation evaluates one input at a time, accumulating the standard deviation with hypot. Slopes use Richardson central differences with step h = 0.001 max(abs(x), s), up to eight widths divided by four. Second-order left and right slopes and the two widths must agree within the supplied curvature and rounding tolerances. Domain edges use a one-sided estimate; a corner, jump or nonfinite slope returns NoOutput. Exact inputs are not varied. A two-standard-deviation excursion outside the domain yields a NearLimit warning. The original nominal error remains Plain. No allocation or correlations are introduced.

Validation: `tests/uncertain_rest.rs` compares uncertainties to analytic derivatives, retains native result bits, and checks domains and corners. The slope unit tests cover smooth functions, one-sided domains, corners, steps and infinite slopes. This is a derivation from the first-order expansion and independent variances; no outside source was read.

## tank_area_u

For A = pi d^2 / 4 the only nonzero derivative is dA/dd = pi d / 2. Thus the independent standard deviation is |pi d / 2| s_d. All nominal tank fields are validated by the plain function; the other fields have zero derivative. The result uses the shared measured result type, as the other measured tank forms do.

Precision: propagation is evaluated in f64 and rounded once for f32. Nominal values are retained bit for bit. A non-finite standard deviation is an error.

Validation: `tests/uncertain_rest_2.rs` checks native bits, analytic derivatives or fixed-seed Monte Carlo with 4000 samples and a five percent bound, and invalid domains.
