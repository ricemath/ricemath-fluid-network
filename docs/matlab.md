# ricemath-fluid-network, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/bl <<cut 1539 chars by kit>>

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. En <<cut 278 chars by kit>>

## Install

The MATLAB and Octave functions are in this repository. They are not in a package registry. Build them from a checkout of the repository. All commands start in the repository root.

- **Supported versions:** Octave 8 or newer, or a MATLAB release with a supported C compiler. Use a Linux or macOS host. Rebuild the code for a different host.
- **Import line:** call each function with its full name, for example `ricemath.fluidnetwork.reynolds(...)`. In Octave, run `pkg load ricemath-fluidnetwork` after you install the package.

## Build with Octave

From the repository root, use the same static library and gateway commands as the gate:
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

Select the host's static library name and system linker flags on other platforms. The gate does not run MATLAB: no MATLAB licence is available. MATLAB
`checkcode` is an owner step (D54). Octave's `pkg` commands and `build_pkg` are for Octave only.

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
- **Errors:** `coefficient` is not finite or is below 0. It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite. The call throws `ricemath:fluidnetwork:invalid_input` <<cut 90 chars by kit>>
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

- **In plain words:** Tells you how much water a node can
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 64679 bytes)
