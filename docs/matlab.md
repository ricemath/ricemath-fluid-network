# ricemath-fluid-network, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. Engineers use it to check a pipe plan before they build it. Developers use it to put these calculations in their own programs. For example, you give it a pipe that is 100 m long and 0.2 m wide, and a flow of 0.05 m^3/s. It tells you how much pressure the water loses in that pipe.

## Install

The MATLAB and Octave functions are in this repository. They are not in a package registry. Build them from a checkout of the repository. All commands start in the repository root.

- **Supported versions:** Octave 8 or newer, or a MATLAB release with a supported C compiler. Use a Linux or macOS host. Rebuild the code for a different host.
- **Import line:** call each function with its full name, for example `ricemath.fluidnetwork.reynolds(...)`. In Octave, run `pkg load ricemath-fluidnetwork` after you install the package.

## Build with Octave

From the repository root, build the static library and gateway:
```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-network-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidnetwork_mex.mex
```

In Octave, still from the repository root:
```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
eval(fileread('matlab/examples/example.m'));
addpath('matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_fluidnetwork_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidnetwork');
```

For normal package use, start a fresh Octave session and use `pkg load ricemath-fluidnetwork`. The builder requires Python 3 to run `tools/matlab/gen_mex.py
--list` for the package index. It writes the tarball only under `out_dir`, which must be outside the repository. Staging is temporary and removed on return or
error. The archive contains the wrappers, helpers, compiled MEX, DESCRIPTION, INDEX, both original licence files and COPYING. There is no install-time compiler
step. `pkg uninstall -local ricemath-fluidnetwork` removes an installed package.

## Build with MATLAB

Build the static library with the cargo command above, then use a supported MATLAB C compiler. On a Unix host, the gateway command is:
```matlab
mex('-R2018a', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_fluid_network_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_fluidnetwork_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Select the host's static library name and system linker flags on other platforms. You can run MATLAB
`checkcode` by hand. Octave's `pkg` commands and `build_pkg` are for Octave only.

## Quick start

The script [matlab/examples/example.m](https://github.com/ricemath/ricemath-fluid-network/blob/main/matlab/examples/example.m) gets five results and then shows one error. All inputs are in SI units.

```matlab
% Hydraulic calculations with synthetic inputs in SI units.
% Copyright (c) 2026 Kevin J. Rice
loss = ricemath.fluidnetwork.hazen_williams_loss(0.1, 100, 0.2, 130);
fprintf('head loss: %.12g m; slope: %.12g\n', loss(1), loss(2));
re = ricemath.fluidnetwork.reynolds(single(0.05), single(0.2), single(1e-6));
fprintf('Re (single): %.12g\n', re);
emitter = ricemath.fluidnetwork.emitter_flow(0.5, 0.5, 20);
fprintf('emitter flow: %.12g m^3/s\n', emitter(1));
pump = ricemath.fluidnetwork.pump_curve_one_point(0.05, 50);
fprintf('pump curve: %.12g %.12g %.12g\n', pump);
factor = ricemath.fluidnetwork.pattern_factor([1, 2, 0.5], 3600, 3600);
fprintf('pattern factor: %.12g\n', factor);
[unused, err] = ricemath.fluidnetwork.reynolds(1, -1, 1);
fprintf('failed call: %.12g %s (%s)\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
head loss: 4.63462693754 m; slope: 85.8264247692
Re (single): 318309.875
emitter flow: 2.2360679775 m^3/s
pump curve: 66.6666666667 6666.66666667 2
pattern factor: 2
failed call: 513 invalid_input (diameter)
```

The last call gives a wrong diameter. With two outputs, the call gives the error as a struct in `err` and does not throw. With one output, the call throws an error that has an identifier. See [Errors](#errors).

## Measured inputs

Start with the plain call. It gives one number.

```matlab
re = ricemath.fluidnetwork.reynolds(0.1, 0.2, 1e-6);
fprintf('re=%.6f\n', re);
```

```text
re=636619.772368
```

A measured input is a struct with the two fields `value` and `std_dev`, in the unit of the argument. You can use it in any argument position and mix it with plain numbers. The call below is the same call as above, with a measured flow and a measured diameter. The plain call does not change. Plain numbers are exact. The measured inputs are independent of each other.

```matlab
plain = ricemath.fluidnetwork.reynolds(0.1, 0.2, 1e-6);
measured = ricemath.fluidnetwork.reynolds(struct('value', 0.1, 'std_dev', 0.002), ...
    struct('value', 0.2, 'std_dev', 0.001), 1e-6);
fprintf('plain    %.6f\n', plain);
fprintf('measured %.6f std_dev %.6f\n', measured.value, measured.std_dev);
fprintf('gradient %.6e %.6e %.6e\n', measured.gradient);
```

```text
plain    636619.772368
measured 636619.772368 std_dev 13124.252824
gradient 6.366198e+06 -3.183099e+06 -6.366198e+11
```

The result is a struct with `value`, `std_dev`, `gradient` and `unavailable`. The gradient is a row with one entry for each argument, in call order. The value is the plain result. A function with two or three results gives a struct array with one element for each result, in the plain order. An element that is not available has `NaN` for `value` and `std_dev`, and its `unavailable` field gives the reason. A call with all plain numbers returns the plain result. A struct array as an argument is an error: pass one scalar struct for each argument.

When the inputs are not independent, use the gradient `g`, the deviations `u` and the correlations `r`. The variance is the sum over `i` and `j` of `g(i) * g(j) * u(i) * u(j) * r(i, j)`. This example uses a correlation of 0.5 between the flow and the diameter.

```matlab
measured = ricemath.fluidnetwork.reynolds(struct('value', 0.1, 'std_dev', 0.002), ...
    struct('value', 0.2, 'std_dev', 0.001), 1e-6);
u = [0.002, 0.001, 0];
r = [1, 0.5, 0; 0.5, 1, 0; 0, 0, 1];
weighted = measured.gradient .* u;
fprintf('independent %.6f correlated %.6f\n', sqrt(sum(weighted .^ 2)), sqrt(weighted * r * weighted'));
```

```text
independent 13124.252824 correlated 11476.826161
```

Errors and warnings:

- A negative, infinite or not-a-number `std_dev` throws an error with the identifier `ricemath:fluidnetwork:invalid_input` and a message that names `std_dev`. An invalid value gives the same error as the plain call.
- When the interval of two standard deviations leaves the range of an input, or comes near a corner, the call still returns the result and gives a warning with the identifier `ricemath:fluidnetwork:near_limit` that names the input.
- When a result changes by a step across a seam inside the interval, that result is `NaN` and its `unavailable` field gives the reason. When no result is left, the call gives the `no_value` error.
- A RiceMath Uncertain handle that is stored as a double is a plain number to MATLAB. The call cannot detect it, and it is treated as exact. Pass a struct with `value` and `std_dev`, and use the gradient for inputs that are not independent.

All functions of this page that take real numbers and have a core uncertainty form accept measured inputs: `emitter_flow`, `pressure_demand`, `reynolds`, `darcy_friction_factor`, `colebrook_friction_factor`, `churchill_friction_factor`, `haaland_friction_factor`, `darcy_weisbach_loss`, `darcy_weisbach_loss_cw`, `hazen_williams_resistance`, `hazen_williams_loss`, `hazen_williams_loss_rhw`, `manning_loss`, `minor_loss`, `pump_curve_one_point`, `bulk_decay`, `wall_rate_first_order`, `pipe_travel_time`, `pipe_step_outlet_lag` and `tank_cmix_step`. `matlab/tests/test_measured.m` checks them against `tests/data/uncertain_reference.tsv`.

The guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md) has a worked example, warnings, unavailable outputs and linked inputs.

## Functions

Every function is in the `ricemath.fluidnetwork` namespace. Click a name to go to its section. All values use SI units. Pressure is a head in m of water. The results describe how water moves. They do not say that a network is good enough.

| Function | What it does |
|---|---|
| [`emitter_flow`](#emitter_flow) | Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. |
| [`pressure_demand`](#pressure_demand) | Tells you how much water a node can give when the pressure is low. |
| [`reynolds`](#reynolds) | Tells you if the flow in a full pipe is smooth or turbulent. |
| [`darcy_friction_factor`](#darcy_friction_factor) | Tells you how much the pipe wall resists the flow. |
| [`darcy_weisbach_loss`](#darcy_weisbach_loss) | Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. |
| [`colebrook_friction_factor`](#colebrook_friction_factor) | Gives the Darcy friction factor of a pipe in turbulent flow, with its slope. |
| [`churchill_friction_factor`](#churchill_friction_factor) | Gives the Darcy friction factor of a pipe from one formula that is good for smooth flow, turbulent flow and the range between. |
| [`haaland_friction_factor`](#haaland_friction_factor) | Gives the Darcy friction factor of a pipe from a short formula that needs no repeated steps. |
| [`hazen_williams_resistance`](#hazen_williams_resistance) | Gives one number that describes how much a pipe resists the flow. |
| [`hazen_williams_loss`](#hazen_williams_loss) | Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. |
| [`work_len`](#work_len) | Tells you how many values the work buffer of a network solve must hold. |
| [`flow_unit_factor`](#flow_unit_factor) | Gives the number that turns a flow in a file unit into m^3/s. |
| [`manning_loss`](#manning_loss) | Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall. |
| [`hazen_williams_loss_rhw`](#hazen_williams_loss_rhw) | Tells you how much head the water loses in a pipe, with the Hazen-Williams law rounded near zero flow so the slope stays above 0. |
| [`darcy_weisbach_loss_cw`](#darcy_weisbach_loss_cw) | Tells you how much head the water loses in a pipe, with a law that fits slow flow, fast flow and the range between them. |
| [`minor_loss`](#minor_loss) | Tells you how much head the water loses in a fitting, such as a bend or a valve. |
| [`pipe_loss`](#pipe_loss) | Tells you the total head loss of one pipe, with its fittings, by the law that you choose. |
| [`pump_curve_one_point`](#pump_curve_one_point) | Builds a pump curve from one design point. |
| [`pump_curve_three_points`](#pump_curve_three_points) | Builds a pump curve from three measured points. |
| [`pump_gain`](#pump_gain) | Tells you how much head a pump adds at a given flow and speed. |
| [`pump_flow_at_head`](#pump_flow_at_head) | Gives the flow that a pump delivers at a given head, and the slope. |
| [`tank_area`](#tank_area) | Tells you the floor area of a round tank. |
| [`tank_volume`](#tank_volume) | Tells you how much water a round tank holds at a given level. |
| [`tank_step`](#tank_step) | Tells you the new water level of a tank after some time at a given inflow. |
| [`tank_fill_time`](#tank_fill_time) | Gives the time that a tank needs to reach its full level or its empty level at a constant inflow. |
| [`ldlt_solve`](#ldlt_solve) | Solves the linear equations A x = b for a symmetric matrix A. |
| [`pattern_factor`](#pattern_factor) | Tells you the demand multiplier for a time, from a pattern that repeats. |
| [`check_slices`](#check_slices) | Checks that your buffers have the right sizes for a network solve. |
| [`gga_solve`](#gga_solve) | Finds the head at each junction and the flow in each pipe of a network, for one moment in time. |
| [`curve_tank_volume`](#curve_tank_volume) | Gives the water volume of a tank that has a level-volume curve, at a given level. |
| [`curve_tank_level`](#curve_tank_level) | Gives the water level of a tank that has a level-volume curve, at a given volume. |
| [`curve_tank_fill_time`](#curve_tank_fill_time) | Gives the time that a tank with a level-volume curve needs to reach its limit level at a constant inflow. |
| [`curve_tank_step`](#curve_tank_step) | Gives the new water level of a tank with a level-volume curve after one time step. |
| [`bulk_decay`](#bulk_decay) | Gives the concentration after a first-order decay in the bulk water, in mg/L. |
| [`wall_rate_first_order`](#wall_rate_first_order) | Gives the first-order wall reaction rate, with mass transfer, in 1/s. |
| [`node_mix`](#node_mix) | Gives the concentration after inflows mix at a node. |
| [`pipe_travel_time`](#pipe_travel_time) | Gives the time that water needs to travel along a pipe, in s. |
| [`pipe_step_outlet_lag`](#pipe_step_outlet_lag) | Gives the outlet concentration of a pipe after a step change at the inlet. |
| [`tank_cmix_step`](#tank_cmix_step) | Gives the new concentration of a completely mixed tank after one step. |
| [`tank_fifo_outflow`](#tank_fifo_outflow) | Gives the concentration of the water that leaves a first-in first-out tank. |
| [`tank_lifo_outflow`](#tank_lifo_outflow) | Gives the concentration of the water that leaves a last-in first-out tank. |
| [`tank_event_time_lin`](#tank_event_time_lin) | Gives the time in a step at which a round tank reaches a level. |
| [`curve_tank_event_time_lin`](#curve_tank_event_time_lin) | Gives the time in a step at which a tank with a level-volume curve reaches a level. |
| [`event_step`](#event_step) | Gives the step length, shortened when an event comes first. |

### `emitter_flow`

- **In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

- **Call:** `ricemath.fluidnetwork.emitter_flow(coefficient, exponent, pressure)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coefficient` | real numeric scalar (double or single) | see meaning | flow in m^3/s at 1 m of pressure head | Finite and 0 or more. |
| `exponent` | real numeric scalar (double or single) | none | power of the pressure, no unit | Finite and more than 0. |
| `pressure` | real numeric scalar (double or single) | m | pressure head in m | Finite. Do not give Pa. |

- **Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0. Class: `double`, or `single` when any input is `single`.
- **Errors:** `coefficient` is not finite or is below 0. It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.emitter_flow(0.5, 0.5, 20);
fprintf('%.12g\n', result);
```

```text
2.2360679775
0.0559016994375
```

- **Method:** A power law of the pressure head.

### `pressure_demand`

- **In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

- **Call:** `ricemath.fluidnetwork.pressure_demand(required, p_min, p_required, pressure, exponent)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `required` | real numeric scalar (double or single) | m^3/s | full demand in m^3/s | Finite and 0 or more. |
| `p_min` | real numeric scalar (double or single) | see meaning | pressure head in m at or below which the flow is 0 | Finite. |
| `p_required` | real numeric scalar (double or single) | see meaning | pressure head in m at or above which the flow is the full demand | Finite and more than `p_min`. |
| `pressure` | real numeric scalar (double or single) | m | the pressure head in m | Finite. It is the fourth argument. |
| `exponent` | real numeric scalar (double or single) | none | power for the range between the two limits, no unit | Finite and more than 0. |

- **Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. Class: `double`, or `single` when any input is `single`.
- **Errors:** `required` is not finite or is below 0. It also fails when a pressure is not finite, when `p_required` is not more than `p_min`, when `exponent` is not finite or is not more than 0, or when a result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.pressure_demand(0.02, 0, 20, 15, 0.5);
fprintf('%.12g\n', result);
```

```text
0.0173205080757
0.00057735026919
```

- **Method:** Between the two limits the flow is the full demand times a power of the share of the pressure range.

### `reynolds`

- **In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

- **Call:** `ricemath.fluidnetwork.reynolds(q, diameter, viscosity)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | real numeric scalar (double or single) | m^3/s | flow in m^3/s | Finite. The sign is ignored. |
| `diameter` | real numeric scalar (double or single) | m | inside diameter in m | Finite and more than 0. |
| `viscosity` | real numeric scalar (double or single) | m^2/s | kinematic viscosity of the water in m^2/s | Finite and more than 0. Do not give dynamic viscosity. |

- **Result:** The Reynolds number, no unit. Class: `double`, or `single` when any input is `single`.
- **Errors:** `q` is not finite. It also fails when `diameter` or `viscosity` is not finite or is not more than 0, or when the result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.reynolds(0.1, 0.2, 0.000001);
fprintf('%.12g\n', result);
```

```text
636619.772368
```

- **Method:** Flow speed times diameter, divided by the viscosity.

### `darcy_friction_factor`

- **In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

- **Call:** `ricemath.fluidnetwork.darcy_friction_factor(re, rel_roughness)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | real numeric scalar (double or single) | none | Reynolds number, no unit | Finite and more than 0. |
| `rel_roughness` | real numeric scalar (double or single) | none | wall roughness divided by diameter, no unit | Finite and 0 or more. Do not give the roughness in m. |

- **Result:** The Darcy friction factor, no unit. Class: `double`, or `single` when any input is `single`.
- **Errors:** `re` is not finite or is not more than 0. It also fails when `rel_roughness` is not finite or is below 0, or when the result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.darcy_friction_factor(100000, 0.001);
fprintf('%.12g\n', result);
```

```text
0.022342412164
```

- **Method:** A straight formula for smooth flow, the Swamee-Jain formula for turbulent flow, and a smooth blend between them.

### `darcy_weisbach_loss`

- **In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

- **Call:** `ricemath.fluidnetwork.darcy_weisbach_loss(q, length, diameter, roughness, viscosity)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | real numeric scalar (double or single) | m^3/s | flow in m^3/s | Finite. |
| `length` | real numeric scalar (double or single) | m | pipe length in m | Finite and more than 0. |
| `diameter` | real numeric scalar (double or single) | m | inside diameter in m | Finite and more than 0. |
| `roughness` | real numeric scalar (double or single) | m | wall roughness in m | Finite and 0 or more. Do not give mm or a relative value. |
| `viscosity` | real numeric scalar (double or single) | m^2/s | kinematic viscosity in m^2/s | Finite and more than 0. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. Class: `double`, or `single` when any input is `single`.
- **Errors:** `q` is not finite. It also fails when `length`, `diameter` or `viscosity` is not finite or is not more than 0, when `roughness` is not finite or is below 0, or when a result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.darcy_weisbach_loss(0.05, 100, 0.2, 0.0001, 0.000001);
fprintf('%.12g\n', result);
```

```text
1.17871477778
45.5477605351
```

- **Method:** The Darcy-Weisbach formula with the friction factor of `darcy_friction_factor`.

### `colebrook_friction_factor`

- **In plain words:** Gives the Darcy friction factor of a pipe in turbulent flow, with its slope. Use it when you want the Colebrook-White value.

- **Call:** `ricemath.fluidnetwork.colebrook_friction_factor(re, rel_roughness)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | real numeric scalar (double or single) | none | Reynolds number, no unit | Finite and 4000 or more. |
| `rel_roughness` | real numeric scalar (double or single) | none | wall roughness divided by diameter, no unit | Finite, from 0 to 1. |

- **Result:** A pair `[f, df/dRe]`: the friction factor and its slope. Neither has a unit. Class: `double`, or `single` when any input is `single`.
- **Errors:** `re` or `rel_roughness` is not finite or is out of range, or a result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.colebrook_friction_factor(100000, 0.001);
fprintf('%.12g\n', result);
```

```text
0.0221745359445
-2.09904404115e-08
```

- **Method:** The Colebrook-White equation for the friction factor.

### `churchill_friction_factor`

- **In plain words:** Gives the Darcy friction factor of a pipe from one formula that is good for smooth flow, turbulent flow and the range between.

- **Call:** `ricemath.fluidnetwork.churchill_friction_factor(re, rel_roughness)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | real numeric scalar (double or single) | none | Reynolds number, no unit | Finite and more than 0. |
| `rel_roughness` | real numeric scalar (double or single) | none | wall roughness divided by diameter, no unit | Finite, from 0 to 1. |

- **Result:** The friction factor, no unit. Class: `double`, or `single` when any input is `single`.
- **Errors:** `re` or `rel_roughness` is not finite or is out of range, or the result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.churchill_friction_factor(100000, 0.001);
fprintf('%.12g\n', result);
```

```text
0.0223432355077
```

- **Method:** The Churchill equation for the friction factor.

### `haaland_friction_factor`

- **In plain words:** Gives the Darcy friction factor of a pipe from a short formula that needs no repeated steps.

- **Call:** `ricemath.fluidnetwork.haaland_friction_factor(re, rel_roughness)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | real numeric scalar (double or single) | none | Reynolds number, no unit | Finite and more than 0. |
| `rel_roughness` | real numeric scalar (double or single) | none | wall roughness divided by diameter, no unit | Finite, from 0 to 1. |

- **Result:** The friction factor, no unit. Class: `double`, or `single` when any input is `single`.
- **Errors:** `re` or `rel_roughness` is not finite or is out of range, or the result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.haaland_friction_factor(100000, 0.001);
fprintf('%.12g\n', result);
```

```text
0.0219662140141
```

- **Method:** The Haaland equation for the friction factor.

### `hazen_williams_resistance`

- **In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

- **Call:** `ricemath.fluidnetwork.hazen_williams_resistance(length, diameter, c)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | real numeric scalar (double or single) | m | pipe length in m | Finite and more than 0. |
| `diameter` | real numeric scalar (double or single) | m | inside diameter in m | Finite and more than 0. |
| `c` | real numeric scalar (double or single) | none | Hazen-Williams roughness number, no unit | Finite and more than 0. |

- **Result:** The resistance `r`, so that the loss is `r` times the flow to a power. Class: `double`, or `single` when any input is `single`.
- **Errors:** `length`, `diameter` or `c` is not finite or is not more than 0. It also fails when the result is too large for the number type (this can happen in `f32` for a very small pipe). The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.hazen_williams_resistance(100, 0.2, 130);
fprintf('%.12g\n', result);
```

```text
329.508508531
```

- **Method:** One formula with the Hazen-Williams constant and the pipe size.

### `hazen_williams_loss`

- **In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

- **Call:** `ricemath.fluidnetwork.hazen_williams_loss(q, length, diameter, c)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | real numeric scalar (double or single) | m^3/s | flow in m^3/s | Finite. A negative value means the water flows the other way. |
| `length` | real numeric scalar (double or single) | m | pipe length in m | Finite and more than 0. |
| `diameter` | real numeric scalar (double or single) | m | inside diameter in m | Finite and more than 0. Do not give mm. |
| `c` | real numeric scalar (double or single) | none | Hazen-Williams roughness number, no unit | Finite and more than 0. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope (never below 0). Class: `double`, or `single` when any input is `single`.
- **Errors:** `q` is not finite. It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite in the number type. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.hazen_williams_loss(0.1, 100, 0.2, 130);
fprintf('%.12g\n', result);
```

```text
4.63462693754
85.8264247692
```

- **Method:** The Hazen-Williams power law of the flow, with its exact slope.

### `hazen_williams_loss_rhw`

- **In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it in a solver that needs a slope above 0 at zero flow.

- **Call:** `ricemath.fluidnetwork.hazen_williams_loss_rhw(q, length, diameter, c)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | real numeric scalar (double or single) | m^3/s | flow in m^3/s | Finite. A negative value means the water flows the other way. |
| `length` | real numeric scalar (double or single) | m | pipe length in m | Finite and more than 0. |
| `diameter` | real numeric scalar (double or single) | m | inside diameter in m | Finite and more than 0. Do not give mm. |
| `c` | real numeric scalar (double or single) | none | Hazen-Williams roughness number, no unit | Finite and more than 0. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope. Class: `double`, or `single` when any input is `single`.
- **Errors:** `q` is not finite. It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite in the number type. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.hazen_williams_loss_rhw(0.1, 100, 0.2, 130);
fprintf('%.12g\n', result);
```

```text
4.62514392957
85.6576655756
```

- **Method:** The Hazen-Williams power law of the flow, rounded near zero flow, with its exact slope.

### `darcy_weisbach_loss_cw`

- **In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. It uses the laminar law for slow flow, a blend in the middle range and the Colebrook-White law for fast flow.

- **Call:** `ricemath.fluidnetwork.darcy_weisbach_loss_cw(q, length, diameter, roughness, viscosity)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | real numeric scalar (double or single) | m^3/s | flow in m^3/s | Finite. |
| `length` | real numeric scalar (double or single) | m | pipe length in m | Finite and more than 0. |
| `diameter` | real numeric scalar (double or single) | m | inside diameter in m | Finite and more than 0. |
| `roughness` | real numeric scalar (double or single) | m | wall roughness in m | Finite and 0 or more. Do not give mm or a relative value. |
| `viscosity` | real numeric scalar (double or single) | m^2/s | kinematic viscosity of the water in m^2/s | Finite and more than 0. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope. Class: `double`, or `single` when any input is `single`.
- **Errors:** `q` is not finite. It also fails when `length`, `diameter` or `viscosity` is not finite or is not more than 0, when `roughness` is not finite or is below 0, or when a result is not finite in the number type. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.darcy_weisbach_loss_cw(0.05, 100, 0.2, 0.0001, 0.000001);
fprintf('%.12g\n', result);
```

```text
1.17104879182
45.2421254157
```

- **Method:** The Darcy-Weisbach loss with a friction factor from the Reynolds number: laminar below 2000, a linear blend to 4000, then Colebrook-White.

### `work_len`

- **In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

- **Call:** `ricemath.fluidnetwork.work_len(junctions, pipes)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `junctions` | integer scalar | junctions | the number of junctions | A count, 0 or more. |
| `pipes` | integer scalar | pipes | the number of pipes | A count, 0 or more. Keep both counts small enough that the result fits in the integer type. |

- **Result:** The length of the work buffer, as a count of values. Class: `double`, or `single` when any input is `single`.
- **Errors:** It never fails. It does not check the counts. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.work_len(10, 12);
fprintf('%.12g\n', result);
```

```text
134
```

- **Method:** The number of junctions squared, plus the number of junctions, plus two times the number of pipes.

### `flow_unit_factor`

- **In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

- **Call:** `ricemath.fluidnetwork.flow_unit_factor(units)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `units` | integer scalar | see meaning | the flow unit that `inp_read` returned (for example gallons per minute or litres per second) | none |

- **Result:** The factor. Multiply a file flow by it to get m^3/s. Class: `double`, or `single` when any input is `single`.
- **Errors:** It never fails. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**
  This page shows no printed result for this function. The call form above is the one to use.

- **Method:** A fixed table of exact unit definitions.

### `manning_loss`

- **In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

- **Call:** `ricemath.fluidnetwork.manning_loss(q, length, diameter, n)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | real numeric scalar (double or single) | m^3/s | flow in m^3/s | Finite. |
| `length` | real numeric scalar (double or single) | m | pipe length in m | Finite and more than 0. |
| `diameter` | real numeric scalar (double or single) | m | inside diameter in m | Finite and more than 0. |
| `n` | real numeric scalar (double or single) | s/m^(1/3) | Manning roughness in s/m^(1/3) | Finite and more than 0. Do not give a Hazen-Williams C. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. Class: `double`, or `single` when any input is `single`.
- **Errors:** `q` is not finite. It also fails when `length`, `diameter` or `n` is not finite or is not more than 0, or when a result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.manning_loss(0.05, 100, 0.2, 0.013);
fprintf('%.12g\n', result);
```

```text
2.32398664912
92.9594659648
```

- **Method:** The Manning formula for a pipe that is full.

### `minor_loss`

- **In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

- **Call:** `ricemath.fluidnetwork.minor_loss(q, diameter, k)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | real numeric scalar (double or single) | m^3/s | flow in m^3/s | Finite. |
| `diameter` | real numeric scalar (double or single) | m | inside diameter in m | Finite and more than 0. |
| `k` | real numeric scalar (double or single) | none | loss coefficient of the fitting, no unit | Finite and 0 or more. It is not a length. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. Class: `double`, or `single` when any input is `single`.
- **Errors:** `q` is not finite. It also fails when `diameter` is not finite or is not more than 0, when `k` is not finite or is below 0, or when a result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.minor_loss(0.05, 0.2, 2);
fprintf('%.12g\n', result);
```

```text
0.258297134196
10.3318853678
```

- **Method:** The loss is `k` times the velocity head of the flow.

### `pipe_loss`

- **In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

- **Call:** `ricemath.fluidnetwork.pipe_loss(law, pipe, q)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | scalar struct | see meaning | the law to use: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s, more than 0) or Chezy-Manning | none |
| `pipe` | scalar struct | see meaning | the pipe data | `length`, `diameter` and `roughness` are finite and more than 0. `minor_loss` is finite and 0 or more. The roughness is a C value, a wall roughness in m or a Manning n, as `law` says. |
| `q` | real numeric scalar (double or single) | m^3/s | flow in m^3/s | Finite. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. Class: `double`, or `single` when any input is `single`.
- **Errors:** The viscosity of the law is not finite or is not more than 0. It also fails when the pipe data are out of range, when `q` is not finite, or when a result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**
  This page shows no printed result for this function. The call form above is the one to use.

- **Method:** The chosen law gives the main loss. The loss of the fittings is added when `minor_loss` is more than 0.

### `pump_curve_one_point`

- **In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

- **Call:** `ricemath.fluidnetwork.pump_curve_one_point(flow, head)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flow` | real numeric scalar (double or single) | m^3/s | design flow in m^3/s | Finite and more than 0. |
| `head` | real numeric scalar (double or single) | m | design head in m | Finite and more than 0. |

- **Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2). Class: `double`, or `single` when any input is `single`.
- **Errors:** `flow` or `head` is not finite or is not more than 0. It also fails when a result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.pump_curve_one_point(0.05, 50);
fprintf('%.12g\n', result);
```

```text
66.6666666667
6666.66666667
2
```

- **Method:** The head at no flow is 4/3 of the design head. The head falls to 0 at twice the design flow.

### `pump_curve_three_points`

- **In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

- **Call:** `ricemath.fluidnetwork.pump_curve_three_points(points)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | real 3-by-2 matrix, rows `[flow, head]` | see meaning | three pairs `[flow, head]` | Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0). |

- **Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent. Class: `double`, or `single` when any input is `single`.
- **Errors:** A value is not finite, the first flow is not 0, the flows do not rise, or the heads do not fall. It also fails when `r` or `c` is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.pump_curve_three_points([0, 60; 0.05, 50; 0.1, 30]);
fprintf('%.12g\n', result);
```

```text
60
1153.67572738
1.58496250072
```

- **Method:** It solves for the drop factor and the exponent so that the curve goes through the three points.

### `pump_gain`

- **In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

- **Call:** `ricemath.fluidnetwork.pump_gain(curve, speed, q)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | real matrix N-by-2 `[level, volume]` (tank curve) or real 1-by-3 vector (pump curve) | see meaning | `[h0, r, c]` from a curve function | All values are finite. `h0` is more than 0, `r` is 0 or more and `c` is more than 0. |
| `speed` | real numeric scalar (double or single) | none | speed as a ratio of the full speed (1 is full speed), no unit | Finite and more than 0. Do not give rpm. |
| `q` | real numeric scalar (double or single) | m^3/s | flow in m^3/s | Finite and 0 or more. |

- **Result:** A pair `[h, dh/dq]`: the head gain in m and its slope (never above 0). Class: `double`, or `single` when any input is `single`.
- **Errors:** `curve`, `speed` or `q` is out of range. It also fails when a result is not finite (the slope at no flow when `c` is below 1). The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.pump_gain([60, 1000, 2], 1, 0.05);
fprintf('%.12g\n', result);
```

```text
57.5
-100
```

- **Method:** The curve at full speed, scaled with the pump affinity laws.

### `pump_flow_at_head`

- **In plain words:** Gives the flow that a pump delivers at a given head, and the slope. Use it to find where a pump works.

- **Call:** `ricemath.fluidnetwork.pump_flow_at_head(curve, speed, head)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | real matrix N-by-2 `[level, volume]` (tank curve) or real 1-by-3 vector (pump curve) | none | pump curve `[h0, r, c]`: h0 in m, r in m/(m^3/s)^c, c with no unit | Finite. h0, r and c are more than 0. |
| `speed` | real numeric scalar (double or single) | none | relative speed, no unit | Finite and more than 0. |
| `head` | real numeric scalar (double or single) | m | head in m | Finite, 0 or more and below the shut-off head h0. |

- **Result:** A pair `[q, dq/dhead]`: the flow in m^3/s and its slope. Class: `double`, or `single` when any input is `single`.
- **Errors:** An input is not finite or is out of range, or the head is not below the shut-off head. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.pump_flow_at_head([60, 1000, 2], 1, 55);
fprintf('%.12g\n', result);
```

```text
0.0707106781187
-0.00707106781187
```

- **Method:** The pump curve, solved for the flow and scaled by the relative speed.

### `tank_area`

- **In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

- **Call:** `ricemath.fluidnetwork.tank_area(tank)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | scalar struct | see meaning | the tank data | Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0. |

- **Result:** The area in m^2. Class: `double`, or `single` when any input is `single`.
- **Errors:** A field of the tank is out of range. It also fails when the area is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.tank_area(struct('elevation', 0, 'init_level', 1, 'min_level', 0, 'max_level', 5, 'diameter', 2));
fprintf('%.12g\n', result);
```

```text
3.14159265359
```

- **Method:** Pi times the diameter squared, divided by 4.

### `tank_volume`

- **In plain words:** Tells you how much water a round tank holds at a given level.

- **Call:** `ricemath.fluidnetwork.tank_volume(tank, level)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | scalar struct | see meaning | the tank data, as for `tank_area` | none |
| `level` | real numeric scalar (double or single) | m | water depth above the tank bottom in m | Finite and from `min_level` to `max_level`. |

- **Result:** The volume in m^3. Class: `double`, or `single` when any input is `single`.
- **Errors:** A field of the tank is out of range. It also fails when `level` is not finite or is outside the limits, or when the volume is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.tank_volume(struct('elevation', 0, 'init_level', 1, 'min_level', 0, 'max_level', 5, 'diameter', 2), 2);
fprintf('%.12g\n', result);
```

```text
6.28318530718
```

- **Method:** The area times the level.

### `tank_step`

- **In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

- **Call:** `ricemath.fluidnetwork.tank_step(tank, level, inflow, dt)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | scalar struct | see meaning | the tank data, as for `tank_area` | none |
| `level` | real numeric scalar (double or single) | m | the present depth in m | Finite and from `min_level` to `max_level`. |
| `inflow` | real numeric scalar (double or single) | m^3/s | net flow into the tank in m^3/s | Finite. A negative value means the tank drains. |
| `dt` | real numeric scalar (double or single) | s | time step in s | Finite and more than 0. |

- **Result:** The new level in m. It stays between `min_level` and `max_level`. Class: `double`, or `single` when any input is `single`.
- **Errors:** A field of the tank is out of range or `level` is out of range. It also fails when `inflow` is not finite, when `dt` is not finite or is not more than 0, or when the level is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.tank_step(struct('elevation', 0, 'init_level', 1, 'min_level', 0, 'max_level', 5, 'diameter', 2), 1, 0.01, 60);
fprintf('%.12g\n', result);
```

```text
1.19098593171
```

- **Method:** The level changes by the inflow times `dt`, divided by the area. Then the level is cut to the limits.

### `tank_fill_time`

- **In plain words:** Gives the time that a tank needs to reach its full level or its empty level at a constant inflow.

- **Call:** `ricemath.fluidnetwork.tank_fill_time(tank, level, inflow)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | scalar struct | m | the tank: `elevation`, `init_level`, `min_level`, `max_level` and `diameter`, all in m | Finite. `0 <= min_level <= init_level <= max_level` and `diameter` is more than 0. |
| `level` | real numeric scalar (double or single) | m | water level now in m | Finite and between the tank limits. |
| `inflow` | real numeric scalar (double or single) | m^3/s | flow into the tank in m^3/s | Finite. A positive value fills the tank; a negative value empties it. |

- **Result:** The time in s to reach the limit level. Class: `double`, or `single` when any input is `single`.
- **Errors:** The tank or the level is not valid, or `inflow` is 0 (no value). The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.tank_fill_time(struct('elevation', 0, 'init_level', 1, 'min_level', 0, 'max_level', 5, 'diameter', 2), 1, 0.01);
fprintf('%.12g\n', result);
```

```text
1256.63706144
```

- **Method:** The volume between the level and the limit, divided by the inflow.

### `ldlt_solve`

- **In plain words:** Solves the linear equations A x = b for a symmetric matrix A. Use it for small systems.

- **Call:** `ricemath.fluidnetwork.ldlt_solve(a, b)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real vector | see meaning | the matrix, row by row, in one list | At least n*n values; only the lower triangle is read. Finite. |
| `b` | real vector | see meaning | the right-hand side, n values | Finite. |

- **Result:** The overwritten matrix and the solution, as copies. The inputs do not change. Class: `double`, or `single` when any input is `single`.
- **Errors:** The matrix has no solution (singular), or a value is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**
  This page shows no printed result for this function. The call form above is the one to use.

- **Method:** The LDL^T factorisation of a symmetric matrix.

### `pattern_factor`

- **In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

- **Call:** `ricemath.fluidnetwork.pattern_factor(factors, step, time)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `factors` | real vector | none | the pattern, one or more values with no unit | Each value is finite and 0 or more. |
| `step` | real numeric scalar (double or single) | s | the time that one value lasts, in s | Finite and more than 0. |
| `time` | real numeric scalar (double or single) | s | the time in s | Finite and 0 or more. |

- **Result:** The multiplier, no unit. Class: `double`, or `single` when any input is `single`.
- **Errors:** `factors` is empty or holds a bad value. It also fails when `step` is not finite or is not more than 0, when `time` is not finite or is below 0, or when the result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**

```matlab
result = ricemath.fluidnetwork.pattern_factor([1, 2, 0.5], 3600, 3600);
fprintf('%.12g\n', result);
```

```text
2
```

- **Method:** It counts how many steps have passed and takes that value of the list. The list starts again at its end.

### `check_slices`

- **In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

- **Call:** `ricemath.fluidnetwork.check_slices(net, work, heads, flows)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | scalar struct | see meaning | the network | Only the counts of junctions and pipes are used. |
| `work` | real vector | see meaning | the work buffer | It holds at least `work_len` values. A longer buffer is fine. |
| `heads` | real vector | see meaning | one value for each junction | Fixed-head nodes are not counted. |
| `flows` | real vector | see meaning | one value for each pipe | Closed pipes are counted. |

- **Result:** Nothing, when all sizes are right. Class: `double`, or `single` when any input is `single`.
- **Errors:** `work` is shorter than `work_len`, `heads` does not have one value for each junction, or `flows` does not have one value for each pipe. It checks them in this order. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**
  This page shows no printed result for this function. The call form above is the one to use.

- **Method:** It compares the lengths of the buffers with the counts of the network.

### `gga_solve`

- **In plain words:** Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known.

- **Call:** `ricemath.fluidnetwork.gga_solve(net, loss, options)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | scalar struct | see meaning | the network: junctions (elevation in m, demand in m^3/s), fixed-head nodes (head in m) and pipes | All values are finite and the pipe data are valid. |
| `loss` | function handle | see meaning | a function that gives `[h, dh/dq]` for a pipe and a flow, for example one that calls `pipe_loss` | none |
| `options` | scalar struct | see meaning | the stop rule | `tolerance` is finite and more than 0. `max_iterations` is 1 or more. |

- **Result:** The heads in m and the flows in m^3/s in your buffers, with the number of rounds and the last change. Class: `double`, or `single` when any input is `single`.
- **Errors:** The network, the options or the buffer sizes are not valid. It also fails when a junction has no path of open pipes to a fixed-head node, when the solve does not settle within `max_iterations`, when a result is not finite, or when `loss` fails. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**
  This page shows no printed result for this function. The call form above is the one to use.

- **Method:** The global gradient method: it guesses the flows and improves them in rounds until the change is small.

### `curve_tank_volume`

- **In plain words:** Gives the water volume of a tank that has a level-volume curve, at a given level.

- **Call:** `ricemath.fluidnetwork.curve_tank_volume(curve, level)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | real matrix N-by-2 `[level, volume]` (tank curve) or real 1-by-3 vector (pump curve) | m^3 | table of `[level, volume]` rows: level in m, volume in m^3 | At least 2 rows, finite, not negative, rising. |
| `level` | real numeric scalar (double or single) | m | water level in m | Finite and inside the curve. |

- **Result:** The volume in m^3. Class: `double`, or `single` when any input is `single`.
- **Errors:** The curve is not valid, or the level is outside the curve. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**
  This page shows no printed result for this function. The call form above is the one to use.

- **Method:** Linear interpolation in the level-volume curve.

### `curve_tank_level`

- **In plain words:** Gives the water level of a tank that has a level-volume curve, at a given volume.

- **Call:** `ricemath.fluidnetwork.curve_tank_level(curve, volume)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | real matrix N-by-2 `[level, volume]` (tank curve) or real 1-by-3 vector (pump curve) | m^3 | table of `[level, volume]` rows: level in m, volume in m^3 | At least 2 rows, finite, not negative, rising. |
| `volume` | real numeric scalar (double or single) | m^3 | water volume in m^3 | Finite and inside the curve. |

- **Result:** The level in m. Class: `double`, or `single` when any input is `single`.
- **Errors:** The curve is not valid, or the volume is outside the curve. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**
  This page shows no printed result for this function. The call form above is the one to use.

- **Method:** Linear interpolation in the level-volume curve, read the other way.

### `curve_tank_fill_time`

- **In plain words:** Gives the time that a tank with a level-volume curve needs to reach its limit level at a constant inflow.

- **Call:** `ricemath.fluidnetwork.curve_tank_fill_time(curve, level, inflow)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | real matrix N-by-2 `[level, volume]` (tank curve) or real 1-by-3 vector (pump curve) | m^3 | table of `[level, volume]` rows: level in m, volume in m^3 | At least 2 rows, finite, not negative, rising. |
| `level` | real numeric scalar (double or single) | m | water level now in m | Finite and inside the curve. |
| `inflow` | real numeric scalar (double or single) | m^3/s | flow into the tank in m^3/s | Finite. The sign selects the limit. |

- **Result:** The time in s to reach the limit level. Class: `double`, or `single` when any input is `single`.
- **Errors:** The curve or the level is not valid, or `inflow` is 0 (no value). The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**
  This page shows no printed result for this function. The call form above is the one to use.

- **Method:** The volume between the level and the limit, divided by the inflow.

### `curve_tank_step`

- **In plain words:** Gives the new water level of a tank with a level-volume curve after one time step.

- **Call:** `ricemath.fluidnetwork.curve_tank_step(curve, level, inflow, dt)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | real matrix N-by-2 `[level, volume]` (tank curve) or real 1-by-3 vector (pump curve) | m^3 | table of `[level, volume]` rows: level in m, volume in m^3 | At least 2 rows, finite, not negative, rising. |
| `level` | real numeric scalar (double or single) | m | water level now in m | Finite and inside the curve. |
| `inflow` | real numeric scalar (double or single) | m^3/s | flow into the tank in m^3/s | Finite. A negative value empties the tank. |
| `dt` | real numeric scalar (double or single) | s | time step in s | Finite and more than 0. |

- **Result:** The new level in m. Class: `double`, or `single` when any input is `single`.
- **Errors:** The curve or the level is not valid, or `dt` is not more than 0. The call throws `ricemath:fluidnetwork:invalid_input` (or another `ricemath:fluidnetwork:<kind>` identifier). Correct the input and call again.
- **Example:**
  This page shows no printed result for this function. The call form above is the one to use.

- **Method:** The volume changes by inflow times time; the level is read from the curve.

### `version`

- **In plain words:** Gives the version of the library as text.

- **Call:** `ricemath.fluidnetwork.version()`.
- **Inputs:** None.
- **Result:** The version text. Class: `char`.
- **Errors:** This function gives no error.
- **Example:**
  This page shows no printed result for this function, because the text changes at each release.

- **Method:** The function returns the version text of the core library.

Not in this language: eps_run, eps_run_curve_euler, eps_run_curve_trap, inp_counts, inp_read, inp_write, sparse_pcg_solve

Gateway exclusions: `eps_run`, `eps_run_curve_euler`, `eps_run_curve_trap`, `inp_counts`,
`inp_read`, `inp_write` and `sparse_pcg_solve`. See [language coverage](language-coverage.md)
and the [package README](../matlab/README.md) for the C layouts that have no gateway adapter.

### `bulk_decay`

- **In plain words:** Gives the concentration after a first-order decay in the bulk water, in mg/L.
- **Call:** `ricemath.fluidnetwork.bulk_decay(c0, k, time)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** The value as `double`, or `single` when any input is `single`. Units are mg/L, s, 1/s, m^3, m^3/s and m. A value that does not exist gives an empty result.
- **Errors:** An input is not finite or is out of range. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md`.

### `wall_rate_first_order`

- **In plain words:** Gives the first-order wall reaction rate, with mass transfer, in 1/s.
- **Call:** `ricemath.fluidnetwork.wall_rate_first_order(kw, kf, radius)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** The value as `double`, or `single` when any input is `single`. Units are mg/L, s, 1/s, m^3, m^3/s and m. A value that does not exist gives an empty result.
- **Errors:** An input is not finite or is out of range. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md`.

### `node_mix`

- **In plain words:** Gives the concentration after inflows mix at a node.
- **Call:** `ricemath.fluidnetwork.node_mix(flows, concs)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** The value as `double`, or `single` when any input is `single`. Units are mg/L, s, 1/s, m^3, m^3/s and m. A value that does not exist gives an empty result.
- **Errors:** An input is not finite or is out of range. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md`.

### `pipe_travel_time`

- **In plain words:** Gives the time that water needs to travel along a pipe, in s.
- **Call:** `ricemath.fluidnetwork.pipe_travel_time(length, diameter, flow)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** The value as `double`, or `single` when any input is `single`. Units are mg/L, s, 1/s, m^3, m^3/s and m. A value that does not exist gives an empty result.
- **Errors:** An input is not finite or is out of range. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md`.

### `pipe_step_outlet_lag`

- **In plain words:** Gives the outlet concentration of a pipe after a step change at the inlet.
- **Call:** `ricemath.fluidnetwork.pipe_step_outlet_lag(c_old, c_new, k, travel_time, time)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** The value as `double`, or `single` when any input is `single`. Units are mg/L, s, 1/s, m^3, m^3/s and m. A value that does not exist gives an empty result.
- **Errors:** An input is not finite or is out of range. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md`.

### `tank_cmix_step`

- **In plain words:** Gives the new concentration of a completely mixed tank after one step.
- **Call:** `ricemath.fluidnetwork.tank_cmix_step(volume, conc, c_in, inflow, outflow, dt)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** The value as `double`, or `single` when any input is `single`. Units are mg/L, s, 1/s, m^3, m^3/s and m. A value that does not exist gives an empty result.
- **Errors:** An input is not finite or is out of range. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md`.

### `tank_fifo_outflow`

- **In plain words:** Gives the concentration of the water that leaves a first-in first-out tank.
- **Call:** `ricemath.fluidnetwork.tank_fifo_outflow(volumes, concs, out_volume)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** The value as `double`, or `single` when any input is `single`. Units are mg/L, s, 1/s, m^3, m^3/s and m. A value that does not exist gives an empty result.
- **Errors:** An input is not finite or is out of range. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md`.

### `tank_lifo_outflow`

- **In plain words:** Gives the concentration of the water that leaves a last-in first-out tank.
- **Call:** `ricemath.fluidnetwork.tank_lifo_outflow(volumes, concs, out_volume)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** The value as `double`, or `single` when any input is `single`. Units are mg/L, s, 1/s, m^3, m^3/s and m. A value that does not exist gives an empty result.
- **Errors:** An input is not finite or is out of range. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md`.

### `tank_event_time_lin`

- **In plain words:** Gives the time in a step at which a round tank reaches a level.
- **Call:** `ricemath.fluidnetwork.tank_event_time_lin(tank, level, target, inflow)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** The value as `double`, or `single` when any input is `single`. Units are mg/L, s, 1/s, m^3, m^3/s and m. A value that does not exist gives an empty result.
- **Errors:** An input is not finite or is out of range. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md`.

### `curve_tank_event_time_lin`

- **In plain words:** Gives the time in a step at which a tank with a level-volume curve reaches a level.
- **Call:** `ricemath.fluidnetwork.curve_tank_event_time_lin(curve, level, target, inflow)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** The value as `double`, or `single` when any input is `single`. Units are mg/L, s, 1/s, m^3, m^3/s and m. A value that does not exist gives an empty result.
- **Errors:** An input is not finite or is out of range. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md`.

### `event_step`

- **In plain words:** Gives the step length, shortened when an event comes first.
- **Call:** `ricemath.fluidnetwork.event_step(dt, event, has_event)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** The value as `double`, or `single` when any input is `single`. Units are mg/L, s, 1/s, m^3, m^3/s and m. A value that does not exist gives an empty result.
- **Errors:** An input is not finite or is out of range. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x31-water-quality-tank-events-in.md`.

### `inp_length_factor`

- **In plain words:** Gives the factor that converts the lengths of an `.inp` file to metres.
- **Call:** `ricemath.fluidnetwork.inp_length_factor(units)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** The factor as `double`, or `single` when the input is `single`.
- **Errors:** The unit code is not valid. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `inp_diameter_factor`

- **In plain words:** Gives the factor that converts the pipe diameters of an `.inp` file to metres.
- **Call:** `ricemath.fluidnetwork.inp_diameter_factor(units)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** The factor as `double`, or `single` when the input is `single`.
- **Errors:** The unit code is not valid. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `controls_apply_time`

- **In plain words:** Applies the time controls of a network to the links.
- **Call:** `ricemath.fluidnetwork.controls_apply_time(elevations, fixed, simple, rules, previous, time, links)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** A struct. `changed` is 1 when a link changed, else 0. `links` has one row `[open setting]` for each link. The inputs `single` give `single` numbers. Give `previous` as `[]` when there is no earlier time.
- **Errors:** An input has a wrong size or a value that is not valid. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x30-pumps-and-valves-in-the-solv.md`.

### `controls_apply_pressure`

- **In plain words:** Applies the pressure controls of a network to the links.
- **Call:** `ricemath.fluidnetwork.controls_apply_pressure(elevations, fixed, simple, rules, heads, links)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** A struct. `changed` is 1 when a link changed, else 0. `links` has one row `[open setting]` for each link. The inputs `single` give `single` numbers.
- **Errors:** An input has a wrong size or a value that is not valid. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x30-pumps-and-valves-in-the-solv.md`.

### `controls_apply_rules`

- **In plain words:** Applies the rules of a network and writes the new link states to a second array.
- **Call:** `ricemath.fluidnetwork.controls_apply_rules(elevations, fixed, simple, rules, heads, time, links)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** A struct. `changed` is 1 when a link changed, else 0. `next` has one row `[open setting]` for each link. The input `links` does not change.
- **Errors:** An input has a wrong size or a value that is not valid. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x30-pumps-and-valves-in-the-solv.md`.

### `inp_times_read`

- **In plain words:** Reads the `[TIMES]` section of an `.inp` text.
- **Call:** `ricemath.fluidnetwork.inp_times_read(text)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** A struct with `duration`, `hydraulic_step` and `pattern_step` in seconds.
- **Errors:** The text has a row that is not valid. The call throws `ricemath:fluidnetwork:parse`. Correct the text and call again.
- **Method:** The same Rust function as in `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `inp_pattern_read`

- **In plain words:** Reads the multipliers of one pattern of an `.inp` text.
- **Call:** `ricemath.fluidnetwork.inp_pattern_read(text, id)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** A column of the multipliers.
- **Errors:** The text has a row that is not valid. The call throws `ricemath:fluidnetwork:parse`. Correct the text and call again.
- **Method:** The same Rust function as in `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `inp_curve_read`

- **In plain words:** Reads the points of one curve of an `.inp` text.
- **Call:** `ricemath.fluidnetwork.inp_curve_read(text, id)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** A matrix with one row `[x y]` for each point.
- **Errors:** The text has a row that is not valid. The call throws `ricemath:fluidnetwork:parse`. Correct the text and call again.
- **Method:** The same Rust function as in `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `inp_pump_read`

- **In plain words:** Reads one pump of the `[PUMPS]` section. The index starts at 0.
- **Call:** `ricemath.fluidnetwork.inp_pump_read(text, index)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** A struct with `found`, `id`, `node1`, `node2`, `curve`, `has_power`, `power` and `speed`. `found` is 0 when the pump is not there.
- **Errors:** The text has a row that is not valid. The call throws `ricemath:fluidnetwork:parse`. Correct the text and call again.
- **Method:** The same Rust function as in `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `inp_valve_read`

- **In plain words:** Reads one valve of the `[VALVES]` section. The index starts at 0.
- **Call:** `ricemath.fluidnetwork.inp_valve_read(text, index)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** A struct with `found`, `id`, `node1`, `node2`, `diameter`, `kind` (0 PRV, 1 PSV, 2 PBV, 3 FCV, 4 TCV, 5 GPV), `setting` and `minor_loss`.
- **Errors:** The text has a row that is not valid. The call throws `ricemath:fluidnetwork:parse`. Correct the text and call again.
- **Method:** The same Rust function as in `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `inp_convert_si`

- **In plain words:** Converts the tables of an `.inp` file to SI units.
- **Call:** `ricemath.fluidnetwork.inp_convert_si(units, tables)`. With two outputs, `[result, err] = ...` gives the error as a struct.
- **Result:** A struct with the converted matrices `junctions` (N by 2), `reservoirs` (N by 1), `tanks` (N by 5) and `pipes` (N by 7).
- **Errors:** The unit code is not valid. The call throws `ricemath:fluidnetwork:invalid_input`. Correct the input and call again.
- **Method:** The same Rust function as in `docs/expansion/x32-remaining-inp-sections-pumps.md`.

### `inp_write`

This function is not exposed by the MATLAB gateway. It writes UTF-8 bytes from
`RmInpTables`, including text ID slices that the gateway does not marshal.
`inp_read` needs the same table adapter. `inp_counts` instead returns an
`RmInpCounts` record of four `size_t` counts, which has no gateway output adapter.
Use the Rust or C library for these calls.

## Errors

- With one output, a failed call throws an error. Its identifier is `ricemath:fluidnetwork:<kind>`. The kinds are `invalid_input`, `singular`, `no_convergence`, `no_value`, `parse`, `null_pointer`, `panic` and `unknown_error`. A bad shape or class also throws `invalid_input`. A bad result of a callback throws `ricemath:fluidnetwork:callback`.
- Catch the error with `try ... catch err ... end` and read `err.identifier`.
- With two outputs, `[result, err] = ricemath.fluidnetwork.reynolds(q, diameter, viscosity)` does not throw for a failure of the library. On success `err` is `[]`. On failure `result` is `[]` and `err` has the fields `status`, `kind_name`, `field`, `reason`, `set`, `position` and `message`. The fields `expected`, `found`, `index`, `expected_value` and `found_value` appear only when `set` says so.
- Errors in the shape or class of an input still throw, also with two outputs.

```matlab
try
    ricemath.fluidnetwork.reynolds(1, -1, 1);
catch err
    disp(err.identifier);
end
```

## Number types

- Inputs are real, full numeric arrays. A `double` input gives the double result. If any input is `single`, the call uses single precision and gives a `single` result. The single result comes from a native single calculation.
- A scalar function accepts arrays of compatible shape and gives a result of the broadcast shape. A function that gives several values puts them in the last dimension.
- Input arrays are copied. The call does not change them.
- Counts, indices and codes are whole numbers in a `double`. Node indices start at 0.
- The `version` function gives text.

## Accuracy

The tests call each function in double and in single precision. They compare the result bits with the Rust library on the same inputs, and they compare the error codes and messages. The largest difference is zero: the results are the same bit for bit. A number that you print with `%.12g` shows only 12 digits. Use `num2hex(result)` to see all bits.

The batch functions are in the Rust library only.
Not in this language: batch_kernel, force_scalar_kernel, reynolds_batch, minor_loss_batch

## Release notes

The newest release is first.

- **Unreleased:** MATLAB and Octave functions and this page. They have no package registry. Build them from a checkout, as [Install](#install) shows.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-network/issues).

## API

The table lists every function in `tools/matlab/gen_mex.py --list`. Calls use the full namespace shown. For numerical C exports, each listed name also has an
`_f32` twin. MATLAB names have no precision suffix: double inputs select the double export; any single input (including a numeric field of a scalar struct for
slice calls) selects the single export and single numeric results. The version returns text.

Scalar wrappers accept real, full numeric arrays and broadcast compatible shapes. A scalar result retains the broadcast input shape. Multiple result entries
occupy the last dimension (a scalar call gives a row). Slice calls use vectors or matrices with one record per row and return column vectors, or the named
struct fields below. Pointers, lengths, scratch storage and error detail pointers from the C ABI are handled by the gateway. Inputs are copied; caller arrays
are not modified.

Tank scalar wrappers take a scalar struct `tank` with fields `elevation`, `init_level`, `min_level`, `max_level`, and `diameter`. `pipe_loss` takes a scalar
struct `law` with fields `kind`, `viscosity`, a scalar struct `pipe` with fields `start`, `end`, `length`, `diameter`, `roughness`, `minor_loss`, `open`, and a
flow `q`. Kind is 0 (Hazen-Williams), 1 (Darcy-Weisbach), or 2 (Manning); open is numeric 0 or 1. `pump_gain` and `pump_flow_at_head` take a three-element
vector `curve = [h0, r, c]`. The `points` argument of `pump_curve_three_points` is a 3-by-2 matrix with [flow, head] rows. Flow-unit codes are 0 CFS, 1 GPM, 2
MGD, 3 IMGD, 4 AFD, 5 LPS, 6 LPM, 7 MLD, 8 CMH, 9 CMD. For `curve_tank_*`, `curve` is an N-by-2 matrix [level, volume]; `factors` is a vector.

`net` is a scalar struct: `junctions` is N-by-2 [elevation, demand], `fixed` is a vector of heads, `pipes` is N-by-7 [start, end, length, diameter, roughness,
minor loss, open]. Node indices are zero based, junctions first and then fixed-head nodes. `options` has scalar fields `tolerance` and `max_iterations`. `loss`
is a function handle `[h, slope] = loss(pipe_index, q)` with a zero-based pipe index; both outputs must be real scalars. Callback errors retain their original
identifier. `ldlt_solve` takes a flattened row-major coefficient buffer `a` and vector `b`; the lower triangle is used. The result contains their updated
copies.

The seven excluded numerical and input functions are listed in the
[package README](../matlab/README.md) and [language coverage](language-coverage.md).
The EPS calls require nested model, buffer and result slices; the curve variants
also require `RmEpsCurves` count and point slices. The gateway has no adapters for
these layouts. `sparse_pcg_solve` requires CSR `size_t` index arrays and mutable
solution and work buffers; MATLAB sparse matrices cannot be passed directly as
those C arrays. The generator's `--list-skipped` lists all seven exclusions.
The `error_kind` and `error_kind_name` helpers are used inside the gateway rather
than exposed as namespace functions. See the [C API](c-api.md) for the C surface.

With one output, `result = ricemath.fluidnetwork.reynolds(q, diameter, viscosity)` throws on failure. The identifier is `ricemath:fluidnetwork:<kind_name>`:
kinds include `invalid_input`, `singular`, `no_convergence`, `no_value`, `parse`, `null_pointer`, `panic`, and `unknown_error`. Wrapper validation also throws
`invalid_input`; invalid callback results throw `ricemath:fluidnetwork:callback`.

With two outputs, `[result, err] = ricemath.fluidnetwork.reynolds(q, diameter, viscosity)` returns `err = []` on success, or `result = []` on a C failure. `err`
contains `status` (the full encoded C code), `kind_name`, `field`, `reason`, `set`, `position` (the zero-based argument position, or -1), and `message`. Detail
fields `expected`, `found`, `index`, `expected_value`, and `found_value` appear only when their respective bits 0 through 4 in `set` are present. Wrapper
shape/type checks and callback errors still throw in either output form. Batched C failure discards the whole result.

## Bits

Double and single calls preserve the Rust core's corresponding numeric bits; single selects native f32 computation, rather than rounding a double computation
afterward. Use `num2hex(result)` to inspect floating-point bit patterns.
Formatted decimal example output uses `%.12g`; it is a display check, not a bit-preserving serialization. The MEX gateway copies values and calls the C library;
transcendental operations run through the core's `libm` path. Numeric metadata in results is represented in the selected numeric type. Error detail numbers are
represented as doubles.

## Technical notes

### Lint and tests

The gate replays native result bits, C error codes, messages and the set detail fields.

`tools/gate.sh` runs the generated check (`python3 -I tools/matlab/gen_mex.py --check`), miss_hit `mh_style`, `mh_lint`, and `mh_metric --ci`, gateway C
compiler/lint checks, the MEX build, and every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`. C lint includes gcc, clang-tidy and cppcheck when
available. The native fixture replay is produced by the wasm crate's `fixture_results` example; Octave compares core bits and error forms. The document test
checks the exact script and each output line and requires every listed function to be documented. The package test builds and installs under a temporary prefix
and list file, loads the installed wrappers in a fresh interpreter, calls the library, uninstalls, and removes the temporary folders.

MATLAB lint exceptions use only `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. Generated files must be regenerated,
not edited. The gate prints SKIPPED when an optional tool is absent.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
