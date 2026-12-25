# Uncertain numbers: scope and seams of the public functions

This page is written by `tools/oracle/uncertainty_seams.py` (mpmath, 50 digits). Do not edit it by hand.
In scope: a function that takes real numbers (f64 or f32) and returns a number or a small record of numbers.
A caller who passes no uncertainty sees no change: `tests/plain_api_unchanged.rs` pins the plain calls.

## Scope table

| Function | Scope | Input limits (from `src/`) |
|---|---|---|
| `Controls::apply_pressure` | not in scope | takes arrays, a record of network data or a callback |
| `Controls::apply_rules` | not in scope | takes arrays, a record of network data or a callback |
| `Controls::apply_time` | not in scope | takes arrays, a record of network data or a callback |
| `Controls::new` | not in scope | takes arrays, a record of network data or a callback |
| `Controls::solve` | not in scope | takes arrays, a record of network data or a callback |
| `Network::check` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `Network::nodes` | not in scope | exact or integer result (string, count, size or constant selection) |
| `Options::check` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `Options::standard` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `Tank::check` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `batch_kernel` | not in scope | exact or integer result (string, count, size or constant selection) |
| `bulk_decay` | in scope | c0 >= 0; k finite; time >= 0 |
| `check_slices` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `churchill_friction_factor` | in scope | re > 0; relative roughness in [0, 1] |
| `colebrook_friction_factor` | in scope | re >= 4000; relative roughness in [0, 1] |
| `curve_tank_event_time_lin` | not in scope | takes arrays, a record of network data or a callback |
| `curve_tank_fill_time` | not in scope | takes arrays, a record of network data or a callback |
| `curve_tank_level` | not in scope | takes arrays, a record of network data or a callback |
| `curve_tank_step` | not in scope | takes arrays, a record of network data or a callback |
| `curve_tank_volume` | not in scope | takes arrays, a record of network data or a callback |
| `darcy_friction_factor` | in scope | re > 0; relative roughness >= 0 |
| `darcy_weisbach_loss` | in scope | q finite; length, diameter, viscosity > 0; roughness >= 0 |
| `darcy_weisbach_loss_cw` | in scope | q finite; length, diameter, viscosity > 0; roughness >= 0 |
| `emitter_flow` | in scope | coefficient >= 0; exponent > 0; pressure finite |
| `eps_run` | not in scope | takes arrays, a record of network data or a callback |
| `eps_run_curve_euler` | not in scope | takes arrays, a record of network data or a callback |
| `eps_run_curve_trap` | not in scope | takes arrays, a record of network data or a callback |
| `event_step` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `flow_unit_factor` | not in scope | exact or integer result (string, count, size or constant selection) |
| `gga_solve` | not in scope | takes arrays, a record of network data or a callback |
| `haaland_friction_factor` | in scope | re > 0; relative roughness in [0, 1]; error when the inverse square root is not positive |
| `hazen_williams_loss` | in scope | q finite; length, diameter, c > 0 |
| `hazen_williams_loss_rhw` | in scope | q finite; length, diameter, c > 0 |
| `hazen_williams_resistance` | in scope | length, diameter, c > 0 |
| `inp_convert_si` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `inp_counts` | not in scope | exact or integer result (string, count, size or constant selection) |
| `inp_curve_read` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `inp_diameter_factor` | not in scope | exact or integer result (string, count, size or constant selection) |
| `inp_length_factor` | not in scope | exact or integer result (string, count, size or constant selection) |
| `inp_pattern_read` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `inp_pump_read` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `inp_read` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `inp_times_read` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `inp_valve_read` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `inp_write` | not in scope | helper (validation, setup, unit handling, text read or write, or selection of one input) |
| `ldlt_solve` | not in scope | takes arrays, a record of network data or a callback |
| `manning_loss` | in scope | q finite; length, diameter, n > 0 |
| `minor_loss` | in scope | q finite; diameter > 0; k >= 0 |
| `minor_loss_batch` | not in scope | batch function (slices of inputs, lanes) |
| `node_mix` | not in scope | takes arrays, a record of network data or a callback |
| `pattern_factor` | not in scope | takes arrays, a record of network data or a callback |
| `pipe_loss` | not in scope | takes arrays, a record of network data or a callback |
| `pipe_step_outlet_lag` | in scope | travel_time > 0; time >= 0; c_old, c_new, k as in bulk_decay |
| `pipe_travel_time` | in scope | length, diameter, flow > 0 |
| `pressure_demand` | in scope | required >= 0; p_required > p_min; exponent > 0; all finite |
| `pump_curve_one_point` | in scope | flow > 0; head > 0 |
| `pump_curve_three_points` | not in scope | takes arrays, a record of network data or a callback |
| `pump_flow_at_head` | in scope | curve entries > 0; speed > 0; head >= 0 and below speed^2 times shutoff |
| `pump_gain` | in scope | curve shutoff > 0, coefficient >= 0, exponent > 0; speed > 0; q >= 0 |
| `reynolds` | in scope | q finite; diameter > 0; viscosity > 0 |
| `reynolds_batch` | not in scope | batch function (slices of inputs, lanes) |
| `sparse_pcg_solve` | not in scope | takes arrays, a record of network data or a callback |
| `tank_area` | not in scope | takes arrays, a record of network data or a callback |
| `tank_cmix_step` | in scope | volume > 0; conc, c_in, inflow, outflow, dt >= 0; end volume > 0 |
| `tank_event_time_lin` | not in scope | takes arrays, a record of network data or a callback |
| `tank_fifo_outflow` | not in scope | takes arrays, a record of network data or a callback |
| `tank_fill_time` | not in scope | takes arrays, a record of network data or a callback |
| `tank_lifo_outflow` | not in scope | takes arrays, a record of network data or a callback |
| `tank_step` | not in scope | takes arrays, a record of network data or a callback |
| `tank_volume` | not in scope | takes arrays, a record of network data or a callback |
| `wall_rate_first_order` | in scope | kw >= 0; kf > 0; radius > 0 |
| `work_len` | not in scope | exact or integer result (string, count, size or constant selection) |
| `emitter_flow_u` | not in scope | the uncertain form of `emitter_flow`: it is the function in scope, so it has no uncertain form of its own |
| `emitter_flow_propagate` | not in scope | the lower-level form of `emitter_flow_u`: it is the function in scope, so it has no uncertain form of its own |
| `pressure_demand_u` | not in scope | the uncertain form of `pressure_demand`: it is the function in scope, so it has no uncertain form of its own |
| `pressure_demand_propagate` | not in scope | the lower-level form of `pressure_demand_u`: it is the function in scope, so it has no uncertain form of its own |
| `hazen_williams_resistance_u` | not in scope | the uncertain form of `hazen_williams_resistance`: it is the function in scope, so it has no uncertain form of its own |
| `hazen_williams_resistance_propagate` | not in scope | the lower-level form of `hazen_williams_resistance_u`: it is the function in scope, so it has no uncertain form of its own |
| `hazen_williams_loss_u` | not in scope | the uncertain form of `hazen_williams_loss`: it is the function in scope, so it has no uncertain form of its own |
| `hazen_williams_loss_propagate` | not in scope | the lower-level form of `hazen_williams_loss_u`: it is the function in scope, so it has no uncertain form of its own |
| `hazen_williams_loss_rhw_u` | not in scope | the uncertain form of `hazen_williams_loss_rhw`: it is the function in scope, so it has no uncertain form of its own |
| `hazen_williams_loss_rhw_propagate` | not in scope | the lower-level form of `hazen_williams_loss_rhw_u`: it is the function in scope, so it has no uncertain form of its own |
| `darcy_weisbach_loss_cw_u` | not in scope | the uncertain form of `darcy_weisbach_loss_cw`: it is the function in scope, so it has no uncertain form of its own |
| `darcy_weisbach_loss_cw_propagate` | not in scope | the lower-level form of `darcy_weisbach_loss_cw_u`: it is the function in scope, so it has no uncertain form of its own |
| `manning_loss_u` | not in scope | the uncertain form of `manning_loss`: it is the function in scope, so it has no uncertain form of its own |
| `manning_loss_propagate` | not in scope | the lower-level form of `manning_loss_u`: it is the function in scope, so it has no uncertain form of its own |
| `exact` | not in scope | helper (a constructor of the type `Measured`, not a calculation of a network quantity) |
| `available` | not in scope | helper (an accessor of the type `Output`, not a calculation of a network quantity) |
| `is_available` | not in scope | helper (an accessor of the type `Output`, not a calculation of a network quantity) |
| `into_uncertain` | not in scope | helper (a conversion of the type `Output`, not a calculation of a network quantity) |

## Seams of the functions in scope

A seam is a place where a formula, a clamp or a regime changes. The step is the value of the right side minus the value of
the left side at the seam. The slopes are the derivatives on each side. Rule: the result is corner when the step is at most
1 % of the std_dev that a caller can expect, and jump when it is larger. A typical std_dev is taken as 1 % of the result,
so the limit on the step is 0.01 % of the result. A seam with step 0 and a slope step is a corner.

| Function | Seam (input) | Value step | Slope left | Slope right | Result |
|---|---|---|---|---|---|
| `darcy_friction_factor` | re = 2000, rel_roughness 0.001 | 0.0 | -1.6e-5 | -1.6e-5 | corner |
| `darcy_friction_factor` | re = 4000, rel_roughness 0.001 | 0.0 | -3.0751198e-6 | -3.0751198e-6 | corner |
| `darcy_weisbach_loss` | re = 2000 (q = 0.00031415927 m3/s) | 4.8939784e-55 | 0.2596686 | 0.2596686 | corner |
| `darcy_weisbach_loss` | re = 4000 (q = 0.00062831853 m3/s) | 0.0 | 1.131691 | 1.131691 | corner |
| `darcy_weisbach_loss_cw` | re = 2000 (q = 0.00031415927 m3/s) | 4.8939784e-55 | 0.2596686 | 0.58759491 | corner |
| `darcy_weisbach_loss_cw` | re = 4000 (q = 0.00062831853 m3/s) | 0.0 | 1.584736 | 1.1236472 | corner |
| `emitter_flow` | pressure = 0, exponent 0.5 (right slope taken at 1e-12) | 0.0 | 0.0 | 5000.0 | corner |
| `emitter_flow` | pressure = 0, exponent 1.0 (right slope taken at 1e-12) | 0.0 | 0.0 | 0.01 | corner |
| `emitter_flow` | pressure = 0, exponent 1.5 (right slope taken at 1e-12) | 0.0 | 0.0 | 1.5e-8 | corner |
| `pressure_demand` | pressure = p_min, exponent 0.5 (right slope taken 1e-12 above) | 0.0 | 0.0 | 1118.034 | corner |
| `pressure_demand` | pressure = p_required, exponent 0.5 | 0.0 | 0.00025 | 0.0 | corner |
| `pressure_demand` | pressure = p_min, exponent 1.0 (right slope taken 1e-12 above) | 0.0 | 0.0 | 0.0005 | corner |
| `pressure_demand` | pressure = p_required, exponent 1.0 | 0.0 | 0.0005 | 0.0 | corner |
| `pressure_demand` | pressure = p_min, exponent 2.0 (right slope taken 1e-12 above) | 0.0 | 0.0 | 5.0e-17 | corner |
| `pressure_demand` | pressure = p_required, exponent 2.0 | 0.0 | 0.001 | 0.0 | corner |
| `hazen_williams_loss` | q = 0 (sign change) | 0.0 | 0.0 | 0.0 | corner |
| `hazen_williams_loss_rhw` | q = 0 (sign change) | 0.0 | 0.0 | 0.0 | corner |
| `manning_loss` | q = 0 (sign change) | 0.0 | 0.0 | 0.0 | corner |
| `minor_loss` | q = 0 (sign change) | 0.0 | 0.0 | 0.0 | corner |
| `reynolds` | q = 0 (absolute value) | 0.0 | -6366197.7 | 6366197.7 | corner |
| `pipe_step_outlet_lag` | time = travel_time (c_old 1, c_new 0.5, k 1e-5, travel 100 s) | -0.49950025 | -9.990005e-6 | 0.0 | jump |
| `tank_cmix_step` | inflow - outflow = 0 (branch) against 1e-20 | -8.9461617e-24 | 0.0 | 0.0 | corner |

Ada: the generic package `Ricemath_Fluid_Network.Uncertain` has a same-name overload for each function of this table that has a plain Ada form. The functions reynolds, darcy_friction_factor, churchill_friction_factor, colebrook_friction_factor, haaland_friction_factor, darcy_weisbach_loss and darcy_weisbach_loss_cw have none, because the plain Ada function is missing. `tests/ada_uncertain_coverage.rs` checks this.

Other places read in `src/` with no value step: the argument order of the terms in `churchill_friction_factor` (rounding only),
the stop of the iteration in `colebrook_friction_factor` (an error, never a different formula), and the edge of the input
domain, where the function returns an error and no value: `haaland_friction_factor` (inverse square root not positive) and
`pump_flow_at_head` (head at or above the shutoff). Near the shutoff the flow tends to 0, so the value has no step there.

The Excel XLL has a `_U` twin for each function above that has a C uncertainty form; `tests/xll_coverage.rs` checks this in the gate.
