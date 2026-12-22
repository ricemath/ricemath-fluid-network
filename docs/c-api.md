# C library for ricemath-fluid-network, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/bl <<cut 1539 chars by kit>>

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. It <<cut 102 chars by kit>>

The C library exports 71 functions: 35 for `double`, 34 `_f32` twins for `float` and 2 helpers for error codes. It has no formula of its own. It checks its pointers, calls the Rust function of the same name and writes the result. The header <<cut 35 chars by kit>>

## Install

The library is in this repository. It is in no package registry. Build it from a checkout with Rust 1.85 or later and a C compiler:

```sh
cargo build --release -p ricemath-fluid-network-capi
```

This writes `target/release/libricemath_fluid_network_capi.a` (static) and `target/release/libricemath_fluid_network_capi.so` (shared; the extension is `.dylib` or `.dll` on other systems). Include `capi/include/ricemath_fluidnetwork.h` and <<cut 18 chars by kit>>

```sh
# static
cc -std=c99 -I capi/include prog.c target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm -o prog
# shared
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_fluid_network_capi -ldl -lpthread -lm -o prog
```

For the shared library, set `LD_LIBRARY_PATH=target/release` when you run the program.

## Prebuilt archives

Prebuilt archives are on the releases page: https://github.com/ricemath/ricemath-fluid-network/releases

Each archive is named `ricemath-fluid-network-capi-<version>-<target>.tar.gz`. On Windows, the name ends in `.zip`.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`

Each archive holds `include/ricemath_fluidnetwork.h`, the shared and static libraries in `lib/`, and the licence files.

Each release has a file named `SHA256SUMS.txt`. Download it with the archives. Then check the archives:

```sh
sha256sum -c SHA256SUMS.txt
```

## Quick start

The program `capi/examples/example.c` calls five functions and then one call that fails. It prints the code of each call. The gate builds it against the static and the shared library and compares its output with the block below.

<!-- expected output of capi/examples/example.c -->
```text
hazen_williams_loss: code 0 loss 1.28396098299026 slope 47.5541104811207
reynolds: code 0 value 318309.886183791
emitter_flow: code 0 flow 2.23606797749979 slope 0.0559016994374947
pump_curve_one_point: code 0 a 66.6666666666667
reynolds_f32: code 0 value 318310
failed call: code 513 kind 1 name invalid_input position 1
detail: field diameter reason must be finite and greater than 0
```

## Functions

Each C name is `rm_fluidnetwork_` plus the name of the Rust function. The `_f32` suffix selects the `float` version. Structs are named `Rm<Rust name>` (`RmPipe`, `RmPipe_f32`). Inputs come first, outputs next, the optional detail pointer la <<cut 108 chars by kit>>

| Function | What it gives |
|---|---|
| [`rm_fluidnetwork_hazen_williams_resistance`](#hazen_williams_resistance) | Gives one number that describes how much a pipe resists the flow. |
| [`rm_fluidnetwork_hazen_williams_loss`](#hazen_williams_loss) | Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. |
| [`rm_fluidnetwork_reynolds`](#reynolds) | Tells you if the flow in a full pipe is smooth or turbulent. |
| [`rm_fluidnetwork_darcy_friction_factor`](#darcy_friction_factor) | Tells you how much the pipe wall resists the flow. |
| [`rm_fluidnetwork_darcy_weisbach_loss`](#darcy_weisbach_loss) | Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. |
| [`rm_fluidnetwork_colebrook_friction_factor`](#colebrook_friction_factor) | Gives the friction factor of a pipe and its slope, from the Colebrook equation. |
| [`rm_fluidnetwork_churchill_friction_factor`](#churchill_friction_factor) | Gives the friction factor of a pipe from the Churchill formula. |
| [`rm_fluidnetwork_haaland_friction_factor`](#haaland_friction_factor) | Gives the friction factor of a pipe from the Haaland formula. |
| [`rm_fluidnetwork_manning_loss`](#manning_loss) | Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall. |
| [`rm_fluidnetwork_minor_loss`](#minor_loss) | Tells you how much head the water loses in a fitting, such as a bend or a valve. |
| [`rm_fluidnetwork_pipe_loss`](#pipe_loss) | Tells you the total head loss of one pipe, with its fittings, by the law that you choose. |
| [`rm_fluidnetwork_pump_curve_one_point`](#pump_curve_one_point) | Builds a pump curve from one design point. |
| [`rm_fluidnetwork_pump_curve_three_points`](#pump_curve_three_points) | Builds a pump curve from three measured points. |
| [`rm_fluidnetwork_pump_gain`](#pump_gain) | Tells you how much head a pump adds at a given flow and speed. |
| [`rm_fluidnetwork_pump_flow_at_head`](#pump_flow_at_head) | Gives the flow of a pump at a given head, and the slope. |
| [`rm_fluidnetwork_emitter_flow`](#emitter_flow) | Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. |
| [`rm_fluidnetwork_pressure_demand`](#pressure_demand) | Tells you how much water a node can give when the pressure is low. |
| [`rm_fluidnetwork_tank_area`](#tank_area) | Tells you the floor area of a round tank. |
| [`rm_fluidnetwork_tank_volume`](#tank_volume) | Tells you how much water a round tank holds at a given level. |
| [`rm_fluidnetwork_tank_step`](#tank_step) | Tells you the new water level of a tank after some time at a given inflow. |
| [`rm_fluidnetwork_tank_fill_time`](#tank_fill_time) | Gives the time that a cylindrical tank needs to reach its limit at a constant inflow. |
| [`rm_fluidnetwork_curve_tank_volume`](#curve_tank_volume) | Gives the water volume of a tank that has a volume curve, at a level. |
| [`rm_fluidnetwork_curve_tank_level`](#curve_tank_level) | Gives the level of a tank that has a volume curve, for a volume. |
| [`rm_fluidnetwork_curve_tank_fill_time`](#curve_tank_fill_time) | Gives the time that a tank with a volume curve needs to fill at a constant inflow. |
| [`rm_fluidnetwork_curve_tank_step`](#curve_tank_step) | Gives the level of a tank with a volume curve after one time step. |
| [`rm_fluidnetwork_pattern_factor`](#pattern_factor) | Tells you the demand multiplier for a time, from a pattern that repeats. |
| [`rm_fluidnetwork_gga_solve`](#gga_solve) | Finds the head at each junction and the flow in each pipe of a network, for one moment in time. |
| [`rm_fluidnetwork_eps_run`](#eps_run) | Runs a network through time and gives the heads, flows and tank levels at each step. |
| [`rm_fluidnetwork_inp_counts`](#inp_counts) | Counts the nodes and pipes in the text of a network file. |
| [`rm_fluidnetwork_inp_read`](#inp_read) | Reads a network from the text of a network file into your buffers. |
| [`rm_fluidnetwork_flow_unit_factor`](#flow_unit_factor) | Gives the number that turns a flow in a file unit into m^3/s. |
| [`rm_fluidnetwork_work_len`](#work_len) | Tells you how many values the work buffer of a network solve must hold. |
| [`rm_fluidnetwork_check_slices`](#check_slices) | Checks that your buffers have the right sizes for a network solve. |
| [`rm_fluidnetwork_ldlt_solve`](#ldlt_solve) | Solves a set of linear equations with a symmetric matrix. |

Each example below is the body of `main` in a program that includes `stdio.h` and `ricemath_fluidnetwork.h`.

### `hazen_williams_resistance`

- **In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

- **Call:** `int32_t rm_fluidnetwork_hazen_williams_resistance(double length, double diameter, double c, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_hazen_williams_resistance_f32` has the same arguments with  <<cut 29 chars by kit>>
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` | m | pipe length in m. | Finite and more than 0. |
| `diameter` | `double` | m | inside diameter in m. | Finite and more than 0. |
| `c` | `double` | none | Hazen-Williams roughness number, no unit. | Finite and more than 0. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The resistance `r`, so that the loss is `r` times the flow to a power. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `length`, `diameter` or `c` is not finite or is not more than 0. It also fails when the result is too large for the number type (this can happen in `f32` for a very small pi <<cut 112 chars by kit>>
- **Example:**

```c
double out;
int32_t code = rm_fluidnetwork_hazen_williams_resistance(1000.0, 0.3, 130.0, &out, NULL);
printf("code %d resistance %.15g\n", code, out);
```

```text
code 0 resistance 457.33767838077
```
- **Method:** One formula with the Hazen-Williams constant and the pipe size.

### `hazen_williams_loss`

- **In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

- **Call:** `int32_t rm_fluidnetwork_hazen_williams_loss(double q, double length, double diameter, double c, double (*out)[2], RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_hazen_williams_loss_f32` has the same arguments wi <<cut 32 chars by kit>>
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` | m^3/s | flow in m^3/s. | Finite. A negative value means the water flows the other way. |
| `length` | `double` | m | pipe length in m. | Finite and more than 0. |
| `diameter` | `double` | m | inside diameter in m. | Finite and more than 0. Do not give mm. |
| `c` | `double` | none | Hazen-Williams roughness number, no unit. | Finite and more than 0. |
| `out` | `double (*out)[2]` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope (never below 0). The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `q` is not finite. It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite in the number type. Correct the input a <<cut 88 chars by kit>>
- **Example:**

```c
double out[2];
int32_t code = rm_fluidnetwork_hazen_williams_loss(0.1, 1000.0, 0.3, 130.0, &out, NULL);
printf("code %d loss %.15g slope %.15g\n", code, out[0], out[1]);
```

```text
code 0 loss 6.43257903483717 slope 119.121833978466
```
- **Method:** The Hazen-Williams power law of the flow, with its exact slope.

### `reynolds`

- **In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

- **Call:** `int32_t rm_fluidnetwork_reynolds(double q, double diameter, double viscosity, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_reynolds_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | 
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 61877 bytes)
