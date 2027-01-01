# C library for ricemath-fluid-network, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. It gives heads, flows, losses and levels of a hydraulic model. It never says that a network is adequate.

The C library exports 71 functions: 35 for `double`, 34 `_f32` twins for `float` and 2 helpers for error codes. It has no formula of its own. It checks its pointers, calls the Rust function of the same name and writes the result. The header also works in C++ (C99 and C++11).

## Install

The library is in this repository. It is in no package registry. Build it from a checkout with Rust 1.85 or later and a C compiler:

```sh
cargo build --release -p ricemath-fluid-network-capi
```

This writes `target/release/libricemath_fluid_network_capi.a` (static) and `target/release/libricemath_fluid_network_capi.so` (shared; the extension is `.dylib` or `.dll` on other systems). Include `capi/include/ricemath_fluidnetwork.h` and link one library:

```sh
# static
cc -std=c99 -I capi/include prog.c target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm -o prog
# shared
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_fluid_network_capi -ldl -lpthread -lm -o prog
```

For the shared library, set `LD_LIBRARY_PATH=target/release` when you run the program.

A program finds the shared library where it is installed: the library names itself (its SONAME on Linux, its `@rpath` install name on macOS), so the program looks for it in the folder of the `rpath` or in a standard folder, not in the build folder.

## Prebuilt archives

Prebuilt archives are on the releases page: https://github.com/ricemath/ricemath-fluid-network/releases

Each archive is named `ricemath-fluid-network-capi-<version>-<target>.tar.gz`. On Windows, the name ends in `.zip`.

The normal archive comes first in the table. It runs on every processor of its target, and it is the one to use.

| Archive name ends in | Target | Processor level | Note |
| --- | --- | --- | --- |
| `<target>` | each of the 6 targets below | baseline | Normal archive. Recommended. |
| `x86_64-unknown-linux-gnu-x86-64-v3` | Linux x86-64 | x86-64-v3 | Fixed level build, built with fused multiply-add off. |
| `x86_64-unknown-linux-gnu-x86-64-v4` | Linux x86-64 | x86-64-v4 | Fixed level build, built with fused multiply-add off. |
| `x86_64-pc-windows-msvc-x86-64-v3` | Windows x86-64 | x86-64-v3 | Fixed level build, built with fused multiply-add off. |
| `x86_64-pc-windows-msvc-x86-64-v4` | Windows x86-64 | x86-64-v4 | Fixed level build, built with fused multiply-add off. |

The 6 baseline targets are:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

A level archive is named `ricemath-fluid-network-capi-<version>-<target>-<level>`. Each level build is replayed against the baseline results before it is packed. If the build machine has no x86-64-v4 processor, the archive is built and not run, and the release text says so.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end shows the levels that are supported, for example `x86-64-v3 (supported, searched)`.

A program stops on a processor below the level of its archive. Use the baseline archive when you do not know the processor.

Each archive holds `include/ricemath_fluidnetwork.h`, the shared and static libraries in `lib/`, and the licence files.

Each release has a file named `SHA256SUMS.txt`. Download it with the archives. Then check the archives:

```sh
sha256sum -c SHA256SUMS.txt
```

## Quick start

The program `capi/examples/example.c` calls five functions and then one call that fails. It prints the code of each call.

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

## Number types

- Units are SI: lengths, heads and levels in m, flows in m^3/s, time in s. Pressure arguments are pressure heads in m, not pressures in Pa.
- `double` is the main type. The `_f32` functions use `float`.
- Sizes and counts are `size_t`. Flags are `int32_t`.
- A slice is a pointer and a length. The library keeps no state between calls. Calls on different threads are safe when the output and work buffers are not shared.


Each function with real numbers has up to four forms. The plain form takes `double`. The other forms add an ending to the name.

| Form | Name | Takes | Gives |
|---|---|---|---|
| `double` | `rm_fluidnetwork_NAME` | `double` | `double` |
| `float` | `rm_fluidnetwork_NAME_f32` | `float` | `float` |
| ratio | `rm_fluidnetwork_NAME_ratio` | `rm_ratio` | `rm_ratio` |
| integer | `rm_fluidnetwork_NAME_i64` | `int64_t` | `rm_ratio` |

`rm_ratio` is `struct rm_ratio { int64_t num; int64_t den; }` and means `num / den`. It is in `ricemath_fluidnetwork_forms.h`, which includes the plain header.

The ratio and integer forms round each ratio one time to `double` and run the plain function. They give the exact value of the `double` result. A result that does not fit in an `rm_ratio` is an error of kind `NO_VALUE`, and the output does not change. A denominator of 0 is an error of kind `INVALID_INPUT`. An integer that `double` cannot hold, such as 2^53 + 1, is an error of kind `INVALID_INPUT`; it is not rounded.

The integer form is necessary because C changes an `int64_t` to `double` with no message, also above 2^53. A call of a plain form with such an integer loses the low digits. The integer form refuses it. An `int32_t` goes into the integer form with no loss.

```c
#include <stdio.h>
#include "ricemath_fluidnetwork_forms.h"

int main(void) {
    float f = 0;
    double d = 0;
    rm_ratio r = {0, 0};
    rm_ratio q = {1, 100}, diameter = {1, 5}, viscosity = {1, 1000000};
    rm_fluidnetwork_reynolds_f32(0.01f, 0.2f, 1e-6f, &f, NULL);      /* 63661.9766 */
    rm_fluidnetwork_reynolds(0.01, 0.2, 1e-6, &d, NULL);             /* 63661.977236758139 */
    rm_fluidnetwork_reynolds_ratio(q, diameter, viscosity, &r, NULL); /* 8749635527378325/137438953472 */
    rm_fluidnetwork_reynolds_i64(1, 1, 1, &r, NULL);                  /* 5734161139222659/4503599627370496 */
    printf("%d\n", rm_fluidnetwork_reynolds_i64(9007199254740993LL, 1, 1, &r, NULL)); /* 257: INVALID_INPUT */
    return 0;
}
```

The functions with no ratio and integer form take a list, a structure, an array or a code beside the numbers. The binding of each carries them by pointer, and a form with exact numbers needs a converted copy that the library would have to allocate. These functions keep the plain and `_f32` forms only:
`pipe_loss`, `event_step` (a code beside the numbers); `tank_volume`, `tank_step`, `tank_fill_time`, `tank_event_time_lin` (a tank structure);
`pump_gain`, `pump_flow_at_head` (an array); `node_mix`, `tank_fifo_outflow`, `tank_lifo_outflow`, `pattern_factor`,
`curve_tank_volume`, `curve_tank_level`, `curve_tank_fill_time`, `curve_tank_step`, `curve_tank_event_time_lin` (a list).
The functions with no real number, or with a model, a text or a table as input, have no such form in any language.

## Functions

Each C name is `rm_fluidnetwork_` plus the name of the Rust function. The `_f32` suffix selects the `float` version. Structs are named `Rm<Rust name>` (`RmPipe`, `RmPipe_f32`). Inputs come first, outputs next, the optional detail pointer last. A slice is a pointer and a length. Each function returns an `int32_t` code. The caller owns all buffers.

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
| [`rm_fluidnetwork_eps_run_curve_euler`](#eps_run_curve_euler) | Runs a network through time with tank volume curves and the Euler level step. |
| [`rm_fluidnetwork_eps_run_curve_trap`](#eps_run_curve_trap) | Runs a network through time with tank volume curves and the trapezoidal level step. |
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

- **Call:** `int32_t rm_fluidnetwork_hazen_williams_resistance(double length, double diameter, double c, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_hazen_williams_resistance_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` | m | pipe length in m. | Finite and more than 0. |
| `diameter` | `double` | m | inside diameter in m. | Finite and more than 0. |
| `c` | `double` | none | Hazen-Williams roughness number, no unit. | Finite and more than 0. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The resistance `r`, so that the loss is `r` times the flow to a power. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `length`, `diameter` or `c` is not finite or is not more than 0. It also fails when the result is too large for the number type (this can happen in `f32` for a very small pipe). Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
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

- **Call:** `int32_t rm_fluidnetwork_hazen_williams_loss(double q, double length, double diameter, double c, double (*out)[2], RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_hazen_williams_loss_f32` has the same arguments with `float` in place of `double`.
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
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `q` is not finite. It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite in the number type. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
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

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` | m^3/s | flow in m^3/s. | Finite. The sign is ignored. |
| `diameter` | `double` | m | inside diameter in m. | Finite and more than 0. |
| `viscosity` | `double` | m^2/s | kinematic viscosity of the water in m^2/s. | Finite and more than 0. Do not give dynamic viscosity. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The Reynolds number, no unit. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `q` is not finite. It also fails when `diameter` or `viscosity` is not finite or is not more than 0, or when the result is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double out;
int32_t code = rm_fluidnetwork_reynolds(0.1, 0.2, 1.0e-6, &out, NULL);
printf("code %d value %.15g\n", code, out);
```

```text
code 0 value 636619.772367581
```
- **Method:** Flow speed times diameter, divided by the viscosity.

### `darcy_friction_factor`

- **In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

- **Call:** `int32_t rm_fluidnetwork_darcy_friction_factor(double re, double rel_roughness, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_darcy_friction_factor_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | none | Reynolds number, no unit. | Finite and more than 0. |
| `rel_roughness` | `double` | m | wall roughness divided by diameter, no unit. | Finite and 0 or more. Do not give the roughness in m. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The Darcy friction factor, no unit. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `re` is not finite or is not more than 0. It also fails when `rel_roughness` is not finite or is below 0, or when the result is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double out;
int32_t code = rm_fluidnetwork_darcy_friction_factor(1.0e5, 0.0005, &out, NULL);
printf("code %d factor %.15g\n", code, out);
```

```text
code 0 factor 0.020414920837419
```
- **Method:** A straight formula for smooth flow, the Swamee-Jain formula for turbulent flow, and a smooth blend between them.

### `darcy_weisbach_loss`

- **In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

- **Call:** `int32_t rm_fluidnetwork_darcy_weisbach_loss(double q, double length, double diameter, double roughness, double viscosity, double (*out)[2], RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_darcy_weisbach_loss_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` | m^3/s | flow in m^3/s. | Finite. |
| `length` | `double` | m | pipe length in m. | Finite and more than 0. |
| `diameter` | `double` | m | inside diameter in m. | Finite and more than 0. |
| `roughness` | `double` | m | wall roughness in m. | Finite and 0 or more. Do not give mm or a relative value. |
| `viscosity` | `double` | m^2/s | kinematic viscosity in m^2/s. | Finite and more than 0. |
| `out` | `double (*out)[2]` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `q` is not finite. It also fails when `length`, `diameter` or `viscosity` is not finite or is not more than 0, when `roughness` is not finite or is below 0, or when a result is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double out[2];
int32_t code = rm_fluidnetwork_darcy_weisbach_loss(0.1, 1000.0, 0.3, 0.0003, 1.0e-6, &out, NULL);
printf("code %d loss %.15g slope %.15g\n", code, out[0], out[1]);
```

```text
code 0 loss 6.96051968544356 slope 136.803869201555
```
- **Method:** The Darcy-Weisbach formula with the friction factor of `darcy_friction_factor`.

### `colebrook_friction_factor`

- **In plain words:** Gives the friction factor of a pipe and its slope, from the Colebrook equation. Use it when you want the factor and its slope together.

- **Call:** `int32_t rm_fluidnetwork_colebrook_friction_factor(double re, double rel_roughness, double (*out)[2], RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_colebrook_friction_factor_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `rel_roughness` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `out` | `double (*out)[2]` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The factor and its derivative. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: Re or rel_roughness is not finite or not more than 0. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double out[2];
int32_t code = rm_fluidnetwork_colebrook_friction_factor(1.0e5, 0.0005, &out, NULL);
printf("code %d factor %.15g derivative %.15g\n", code, out[0], out[1]);
```

```text
code 0 factor 0.0203270001581704 derivative -2.66172908438121e-08
```
- **Method:** The Colebrook equation, solved by iteration.

### `churchill_friction_factor`

- **In plain words:** Gives the friction factor of a pipe from the Churchill formula. It works for smooth, turbulent and in-between flow.

- **Call:** `int32_t rm_fluidnetwork_churchill_friction_factor(double re, double rel_roughness, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_churchill_friction_factor_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `rel_roughness` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The factor, no unit. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: Re or rel_roughness is not finite or not more than 0. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double out;
int32_t code = rm_fluidnetwork_churchill_friction_factor(1.0e5, 0.0005, &out, NULL);
printf("code %d factor %.15g\n", code, out);
```

```text
code 0 factor 0.0204196741905486
```
- **Method:** The Churchill formula.

### `haaland_friction_factor`

- **In plain words:** Gives the friction factor of a pipe from the Haaland formula. It is a quick estimate for turbulent flow.

- **Call:** `int32_t rm_fluidnetwork_haaland_friction_factor(double re, double rel_roughness, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_haaland_friction_factor_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `rel_roughness` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The factor, no unit. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: Re or rel_roughness is not finite or not more than 0. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double out;
int32_t code = rm_fluidnetwork_haaland_friction_factor(1.0e5, 0.0005, &out, NULL);
printf("code %d factor %.15g\n", code, out);
```

```text
code 0 factor 0.0200666210829972
```
- **Method:** The Haaland formula.

### `manning_loss`

- **In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

- **Call:** `int32_t rm_fluidnetwork_manning_loss(double q, double length, double diameter, double n, double (*out)[2], RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_manning_loss_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` | m^3/s | flow in m^3/s. | Finite. |
| `length` | `double` | m | pipe length in m. | Finite and more than 0. |
| `diameter` | `double` | m | inside diameter in m. | Finite and more than 0. |
| `n` | `double` | s | Manning roughness in s/m^(1/3). | Finite and more than 0. Do not give a Hazen-Williams C. |
| `out` | `double (*out)[2]` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `q` is not finite. It also fails when `length`, `diameter` or `n` is not finite or is not more than 0, or when a result is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double out[2];
int32_t code = rm_fluidnetwork_manning_loss(0.1, 1000.0, 0.3, 0.013, &out, NULL);
printf("code %d loss %.15g slope %.15g\n", code, out[0], out[1]);
```

```text
code 0 loss 10.694001445816 slope 213.880028916321
```
- **Method:** The Manning formula for a pipe that is full.

### `minor_loss`

- **In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

- **Call:** `int32_t rm_fluidnetwork_minor_loss(double q, double diameter, double k, double (*out)[2], RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_minor_loss_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` | m^3/s | flow in m^3/s. | Finite. |
| `diameter` | `double` | m | inside diameter in m. | Finite and more than 0. |
| `k` | `double` | none | loss coefficient of the fitting, no unit. | Finite and 0 or more. It is not a length. |
| `out` | `double (*out)[2]` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `q` is not finite. It also fails when `diameter` is not finite or is not more than 0, when `k` is not finite or is below 0, or when a result is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double out[2];
int32_t code = rm_fluidnetwork_minor_loss(0.1, 0.3, 2.5, &out, NULL);
printf("code %d loss %.15g slope %.15g\n", code, out[0], out[1]);
```

```text
code 0 loss 0.255108280686928 slope 5.10216561373856
```
- **Method:** The loss is `k` times the velocity head of the flow.

### `pipe_loss`

- **In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

- **Call:** `int32_t rm_fluidnetwork_pipe_loss(RmLaw law, const RmPipe *pipe, double q, double (*out)[2], RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_pipe_loss_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `law` | `RmLaw` | m^2/s | the law to use: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s, more than 0) or Chezy-Manning. | - |
| `pipe` | `const RmPipe *` | m | the pipe data. | `length`, `diameter` and `roughness` are finite and more than 0. `minor_loss` is finite and 0 or more. The roughness is a C value, a wall roughness in m or a Manning n, as `law` says. |
| `q` | `double` | m^3/s | flow in m^3/s. | Finite. |
| `out` | `double (*out)[2]` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** A pair `[h, dh/dq]`: the head loss in m and its slope. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: The viscosity of the law is not finite or is not more than 0. It also fails when the pipe data are out of range, when `q` is not finite, or when a result is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
RmLaw law = {0, 1.0e-6};
RmPipe pipe = {0, 1, 1000.0, 0.3, 130.0, 0.0, 1};
double out[2];
int32_t code = rm_fluidnetwork_pipe_loss(law, &pipe, 0.1, &out, NULL);
printf("code %d loss %.15g slope %.15g\n", code, out[0], out[1]);
```

```text
code 0 loss 6.43257903483717 slope 119.121833978466
```
- **Method:** The chosen law gives the main loss. The loss of the fittings is added when `minor_loss` is more than 0.

### `pump_curve_one_point`

- **In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

- **Call:** `int32_t rm_fluidnetwork_pump_curve_one_point(double flow, double head, double (*out)[3], RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_pump_curve_one_point_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flow` | `double` | m^3/s | design flow in m^3/s. | Finite and more than 0. |
| `head` | `double` | m | design head in m. | Finite and more than 0. |
| `out` | `double (*out)[3]` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2). The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `flow` or `head` is not finite or is not more than 0. It also fails when a result is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double out[3];
int32_t code = rm_fluidnetwork_pump_curve_one_point(0.1, 50.0, &out, NULL);
printf("code %d h0 %.15g r %.15g c %.15g\n", code, out[0], out[1], out[2]);
```

```text
code 0 h0 66.6666666666667 r 1666.66666666667 c 2
```
- **Method:** The head at no flow is 4/3 of the design head. The head falls to 0 at twice the design flow.

### `pump_curve_three_points`

- **In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

- **Call:** `int32_t rm_fluidnetwork_pump_curve_three_points(const double (*points)[3][2], double (*out)[3], RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_pump_curve_three_points_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | `const double (*points)[3][2]` | m^3/s | three pairs `[flow, head]`. | Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0). |
| `out` | `double (*out)[3]` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: A value is not finite, the first flow is not 0, the flows do not rise, or the heads do not fall. It also fails when `r` or `c` is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
const double points[3][2] = {{0.0, 60.0}, {0.1, 50.0}, {0.2, 30.0}};
double out[3];
int32_t code = rm_fluidnetwork_pump_curve_three_points(&points, &out, NULL);
printf("code %d h0 %.15g r %.15g c %.15g\n", code, out[0], out[1], out[2]);
```

```text
code 0 h0 60 r 384.558575793691 c 1.58496250072116
```
- **Method:** It solves for the drop factor and the exponent so that the curve goes through the three points.

### `pump_gain`

- **In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

- **Call:** `int32_t rm_fluidnetwork_pump_gain(const double (*curve)[3], double speed, double q, double (*out)[2], RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_pump_gain_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const double (*curve)[3]` | - | `[h0, r, c]` from a curve function. | All values are finite. `h0` is more than 0, `r` is 0 or more and `c` is more than 0. |
| `speed` | `double` | none | speed as a ratio of the full speed (1 is full speed), no unit. | Finite and more than 0. Do not give rpm. |
| `q` | `double` | m^3/s | flow in m^3/s. | Finite and 0 or more. |
| `out` | `double (*out)[2]` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** A pair `[h, dh/dq]`: the head gain in m and its slope (never above 0). The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `curve`, `speed` or `q` is out of range. It also fails when a result is not finite (the slope at no flow when `c` is below 1). Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double curve[3];
rm_fluidnetwork_pump_curve_one_point(0.1, 50.0, &curve, NULL);
double out[2];
int32_t code = rm_fluidnetwork_pump_gain((const double (*)[3])&curve, 1.0, 0.1, &out, NULL);
printf("code %d gain %.15g slope %.15g\n", code, out[0], out[1]);
```

```text
code 0 gain 50 slope -333.333333333333
```
- **Method:** The curve at full speed, scaled with the pump affinity laws.

### `pump_flow_at_head`

- **In plain words:** Gives the flow of a pump at a given head, and the slope.

- **Call:** `int32_t rm_fluidnetwork_pump_flow_at_head(const double (*curve)[3], double speed, double head, double (*out)[2], RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_pump_flow_at_head_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const double (*curve)[3]` | - | A value or record that the call needs. | The type is in the Call line. |
| `speed` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `head` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `out` | `double (*out)[2]` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The flow in m^3/s and the derivative. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: The curve, speed or head is not valid. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double curve[3];
rm_fluidnetwork_pump_curve_one_point(0.1, 50.0, &curve, NULL);
double out[2];
int32_t code = rm_fluidnetwork_pump_flow_at_head((const double (*)[3])&curve, 1.0, 40.0, &out, NULL);
printf("code %d flow %.15g derivative %.15g\n", code, out[0], out[1]);
```

```text
code 0 flow 0.126491106406735 derivative -0.00237170824512628
```
- **Method:** The inverse of the pump curve.

### `emitter_flow`

- **In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

- **Call:** `int32_t rm_fluidnetwork_emitter_flow(double coefficient, double exponent, double pressure, double (*out)[2], RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_emitter_flow_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coefficient` | `double` | m^3/s | flow in m^3/s at 1 m of pressure head. | Finite and 0 or more. |
| `exponent` | `double` | none | power of the pressure, no unit. | Finite and more than 0. |
| `pressure` | `double` | m | pressure head in m. | Finite. Do not give Pa. |
| `out` | `double (*out)[2]` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `coefficient` is not finite or is below 0. It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double out[2];
int32_t code = rm_fluidnetwork_emitter_flow(0.5, 0.5, 20.0, &out, NULL);
printf("code %d flow %.15g slope %.15g\n", code, out[0], out[1]);
```

```text
code 0 flow 2.23606797749979 slope 0.0559016994374947
```
- **Method:** A power law of the pressure head.

### `pressure_demand`

- **In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

- **Call:** `int32_t rm_fluidnetwork_pressure_demand(double required, double p_min, double p_required, double pressure, double exponent, double (*out)[2], RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_pressure_demand_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `required` | `double` | m^3/s | full demand in m^3/s. | Finite and 0 or more. |
| `p_min` | `double` | m | pressure head in m at or below which the flow is 0. | Finite. |
| `p_required` | `double` | m | pressure head in m at or above which the flow is the full demand. | Finite and more than `p_min`. |
| `pressure` | `double` | m | the pressure head in m. | Finite. It is the fourth argument. |
| `exponent` | `double` | none | power for the range between the two limits, no unit. | Finite and more than 0. |
| `out` | `double (*out)[2]` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `required` is not finite or is below 0. It also fails when a pressure is not finite, when `p_required` is not more than `p_min`, when `exponent` is not finite or is not more than 0, or when a result is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double out[2];
int32_t code = rm_fluidnetwork_pressure_demand(0.01, 5.0, 25.0, 15.0, 0.5, &out, NULL);
printf("code %d flow %.15g slope %.15g\n", code, out[0], out[1]);
```

```text
code 0 flow 0.00707106781186547 slope 0.000353553390593274
```
- **Method:** Between the two limits the flow is the full demand times a power of the share of the pressure range.

### `tank_area`

- **In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

- **Call:** `int32_t rm_fluidnetwork_tank_area(const RmTank *tank, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_tank_area_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | `const RmTank *` | m | the tank data. | Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The area in m^2. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: A field of the tank is out of range. It also fails when the area is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
RmTank tank = {0.0, 2.0, 0.0, 5.0, 10.0};
double out;
int32_t code = rm_fluidnetwork_tank_area(&tank, &out, NULL);
printf("code %d area %.15g\n", code, out);
```

```text
code 0 area 78.5398163397448
```
- **Method:** Pi times the diameter squared, divided by 4.

### `tank_volume`

- **In plain words:** Tells you how much water a round tank holds at a given level.

- **Call:** `int32_t rm_fluidnetwork_tank_volume(const RmTank *tank, double level, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_tank_volume_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | `const RmTank *` | - | the tank data, as for `tank_area`. | - |
| `level` | `double` | m | water depth above the tank bottom in m. | Finite and from `min_level` to `max_level`. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The volume in m^3. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: A field of the tank is out of range. It also fails when `level` is not finite or is outside the limits, or when the volume is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
RmTank tank = {0.0, 2.0, 0.0, 5.0, 10.0};
double out;
int32_t code = rm_fluidnetwork_tank_volume(&tank, 2.0, &out, NULL);
printf("code %d volume %.15g\n", code, out);
```

```text
code 0 volume 157.07963267949
```
- **Method:** The area times the level.

### `tank_step`

- **In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

- **Call:** `int32_t rm_fluidnetwork_tank_step(const RmTank *tank, double level, double inflow, double dt, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_tank_step_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | `const RmTank *` | - | the tank data, as for `tank_area`. | - |
| `level` | `double` | m | the present depth in m. | Finite and from `min_level` to `max_level`. |
| `inflow` | `double` | m^3/s | net flow into the tank in m^3/s. | Finite. A negative value means the tank drains. |
| `dt` | `double` | s | time step in s. | Finite and more than 0. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The new level in m. It stays between `min_level` and `max_level`. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: A field of the tank is out of range or `level` is out of range. It also fails when `inflow` is not finite, when `dt` is not finite or is not more than 0, or when the level is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
RmTank tank = {0.0, 2.0, 0.0, 5.0, 10.0};
double out;
int32_t code = rm_fluidnetwork_tank_step(&tank, 2.0, 0.05, 60.0, &out, NULL);
printf("code %d level %.15g\n", code, out);
```

```text
code 0 level 2.03819718634205
```
- **Method:** The level changes by the inflow times `dt`, divided by the area. Then the level is cut to the limits.

### `tank_fill_time`

- **In plain words:** Gives the time that a cylindrical tank needs to reach its limit at a constant inflow.

- **Call:** `int32_t rm_fluidnetwork_tank_fill_time(const RmTank *tank, double level, double inflow, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_tank_fill_time_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tank` | `const RmTank *` | - | A value or record that the call needs. | The type is in the Call line. |
| `level` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `inflow` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The time in s. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: The tank, level or inflow is not valid. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
RmTank tank = {0.0, 2.0, 0.0, 5.0, 10.0};
double out;
int32_t code = rm_fluidnetwork_tank_fill_time(&tank, 2.0, 0.05, &out, NULL);
printf("code %d time %.15g\n", code, out);
```

```text
code 0 time 4712.38898038469
```
- **Method:** Volume to fill, divided by the inflow.

### `curve_tank_volume`

- **In plain words:** Gives the water volume of a tank that has a volume curve, at a level.

- **Call:** `int32_t rm_fluidnetwork_curve_tank_volume(const double (*curve)[2], size_t curve_len, double level, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_curve_tank_volume_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const double (*curve)[2]` | - | A value or record that the call needs. | The type is in the Call line. |
| `curve_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `level` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The volume in m^3. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: The curve is not valid or the level is outside it. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
const double curve[3][2] = {{0.0, 0.0}, {2.0, 100.0}, {4.0, 250.0}};
double out;
int32_t code = rm_fluidnetwork_curve_tank_volume(curve, 3, 3.0, &out, NULL);
printf("code %d volume %.15g\n", code, out);
```

```text
code 0 volume 175
```
- **Method:** Linear interpolation in the curve.

### `curve_tank_level`

- **In plain words:** Gives the level of a tank that has a volume curve, for a volume.

- **Call:** `int32_t rm_fluidnetwork_curve_tank_level(const double (*curve)[2], size_t curve_len, double volume, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_curve_tank_level_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const double (*curve)[2]` | - | A value or record that the call needs. | The type is in the Call line. |
| `curve_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `volume` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The level in m. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: The curve is not valid or the volume is outside it. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
const double curve[3][2] = {{0.0, 0.0}, {2.0, 100.0}, {4.0, 250.0}};
double out;
int32_t code = rm_fluidnetwork_curve_tank_level(curve, 3, 100.0, &out, NULL);
printf("code %d level %.15g\n", code, out);
```

```text
code 0 level 2
```
- **Method:** Linear interpolation in the curve.

### `curve_tank_fill_time`

- **In plain words:** Gives the time that a tank with a volume curve needs to fill at a constant inflow.

- **Call:** `int32_t rm_fluidnetwork_curve_tank_fill_time(const double (*curve)[2], size_t curve_len, double level, double inflow, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_curve_tank_fill_time_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const double (*curve)[2]` | - | A value or record that the call needs. | The type is in the Call line. |
| `curve_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `level` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `inflow` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The time in s. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: The curve, level or inflow is not valid. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
const double curve[3][2] = {{0.0, 0.0}, {2.0, 100.0}, {4.0, 250.0}};
double out;
int32_t code = rm_fluidnetwork_curve_tank_fill_time(curve, 3, 3.0, 0.5, &out, NULL);
printf("code %d time %.15g\n", code, out);
```

```text
code 0 time 150
```
- **Method:** Volume to fill, divided by the inflow.

### `curve_tank_step`

- **In plain words:** Gives the level of a tank with a volume curve after one time step.

- **Call:** `int32_t rm_fluidnetwork_curve_tank_step(const double (*curve)[2], size_t curve_len, double level, double inflow, double dt, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_curve_tank_step_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curve` | `const double (*curve)[2]` | - | A value or record that the call needs. | The type is in the Call line. |
| `curve_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `level` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `inflow` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `dt` | `double` | - | A value or record that the call needs. | The type is in the Call line. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The new level in m. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: The curve, level, inflow or time step is not valid. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
const double curve[3][2] = {{0.0, 0.0}, {2.0, 100.0}, {4.0, 250.0}};
double out;
int32_t code = rm_fluidnetwork_curve_tank_step(curve, 3, 3.0, 0.5, 60.0, &out, NULL);
printf("code %d level %.15g\n", code, out);
```

```text
code 0 level 3.4
```
- **Method:** Volume balance, then the curve gives the level.

### `pattern_factor`

- **In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

- **Call:** `int32_t rm_fluidnetwork_pattern_factor(const double *factors, size_t factors_len, double step, double time, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_pattern_factor_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `factors` | `const double *` | none | the pattern, one or more values with no unit. | Each value is finite and 0 or more. |
| `factors_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `step` | `double` | s | the time that one value lasts, in s. | Finite and more than 0. |
| `time` | `double` | s | the time in s. | Finite and 0 or more. |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The multiplier, no unit. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `factors` is empty or holds a bad value. It also fails when `step` is not finite or is not more than 0, when `time` is not finite or is below 0, or when the result is not finite. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double factors[3] = {0.8, 1.0, 1.2};
double out;
int32_t code = rm_fluidnetwork_pattern_factor(factors, 3, 3600.0, 5400.0, &out, NULL);
printf("code %d factor %.15g\n", code, out);
```

```text
code 0 factor 1
```
- **Method:** It counts how many steps have passed and takes that value of the list. The list starts again at its end.

### `gga_solve`

- **In plain words:** Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known.

- **Call:** `int32_t rm_fluidnetwork_gga_solve(RmNetwork net, void (*loss)(size_t, double, double *, void *), void *ctx, RmOptions options, double *work, size_t work_len, double *heads, size_t heads_len, double *flows, size_t flows_len, RmStats *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_gga_solve_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | `RmNetwork` | m | the network: junctions (elevation in m, demand in m^3/s), fixed-head nodes (head in m) and pipes. | All values are finite and the pipe data are valid. |
| `loss` | `void (*loss)(size_t, double, double *, void *)` | - | a function that gives `[h, dh/dq]` for a pipe and a flow, for example one that calls `pipe_loss`. | - |
| `ctx` | `void *` | - | A value or record that the call needs. | The type is in the Call line. |
| `options` | `RmOptions` | - | the stop rule. | `tolerance` is finite and more than 0. `max_iterations` is 1 or more. |
| `work` | `double *` | - | A value or record that the call needs. | The type is in the Call line. |
| `work_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `heads` | `double *` | - | A value or record that the call needs. | The type is in the Call line. |
| `heads_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `flows` | `double *` | - | A value or record that the call needs. | The type is in the Call line. |
| `flows_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `out` | `RmStats *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The heads in m and the flows in m^3/s in your buffers, with the number of rounds and the last change. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: The network, the options or the buffer sizes are not valid. It also fails when a junction has no path of open pipes to a fixed-head node, when the solve does not settle within `max_iterations`, when a result is not finite, or when `loss` fails. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** The global gradient method: it guesses the flows and improves them in rounds until the change is small.

### `eps_run`

- **In plain words:** Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling.

- **Call:** `int32_t rm_fluidnetwork_eps_run(RmEpsModel model, RmOptions options, RmEpsBuffers buffers, RmEpsResults results, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_eps_run_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `RmEpsModel` | s | the network, the tanks, the demand pattern and the steps. | Times in s, levels and heads in m, flows in m^3/s. |
| `options` | `RmOptions` | - | as for `gga_solve`. | - |
| `buffers` | `RmEpsBuffers` | - | A value or record that the call needs. | The type is in the Call line. |
| `results` | `RmEpsResults` | - | A value or record that the call needs. | The type is in the Call line. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The heads, flows and tank levels for every step, in your arrays. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: A tank, the network, the pattern, a step, `steps`, the options or a buffer length is not valid. It also fails when the solve of a step fails, or when a time, demand, tank head or inflow is not finite. After an error the arrays hold partial values. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** For each step it sets the demands from the pattern, solves the network with `gga_solve`, and moves each tank with the rule of `tank_step`.

### `eps_run_curve_euler`

- **In plain words:** Runs a network through time like `eps_run`, but each tank can have a table of level and volume, and the level moves with the explicit Euler step.

- **Call:** `int32_t rm_fluidnetwork_eps_run_curve_euler(RmEpsModel model, RmEpsCurves curves, RmOptions options, RmEpsBuffers buffers, RmEpsResults results, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_eps_run_curve_euler_f32` has the same arguments with `float` in place of `double`.
- **Inputs:** As for `eps_run`, and `curves`. `curves.counts` has one value for each tank: the number of points of its curve, or 0 for a round tank. `curves.values` holds the points of all tanks in tank order, as `level, volume` pairs, so its length is twice the sum of the counts. A curve has at least 2 points, in m and m^3, not negative and strictly increasing, and it covers the level limits of its tank. The scratch bytes also hold the copy of the curves, so make them larger than for `eps_run`. The work buffer needs `work_len` values plus one value for each junction and each pipe for the trapezoidal step.
- **Result:** The heads, flows and tank levels for every step, in your arrays. The function returns the status code. The arrays change only on success.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `curves` is not valid (the counts do not match the tanks or the values, or a curve does not cover the level limits), or an error of `eps_run`. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Method:** The Euler or Heun level step on the extended period run. These functions take plain numbers only; there is no uncertain form.

### `eps_run_curve_trap`

- **In plain words:** Runs a network through time like `eps_run`, but each tank can have a table of level and volume, and the level moves with the trapezoidal (Heun) step, which solves the network twice in each step.

- **Call:** `int32_t rm_fluidnetwork_eps_run_curve_trap(RmEpsModel model, RmEpsCurves curves, RmOptions options, RmEpsBuffers buffers, RmEpsResults results, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_eps_run_curve_trap_f32` has the same arguments with `float` in place of `double`.
- **Inputs:** As for `eps_run`, and `curves`. `curves.counts` has one value for each tank: the number of points of its curve, or 0 for a round tank. `curves.values` holds the points of all tanks in tank order, as `level, volume` pairs, so its length is twice the sum of the counts. A curve has at least 2 points, in m and m^3, not negative and strictly increasing, and it covers the level limits of its tank. The scratch bytes also hold the copy of the curves, so make them larger than for `eps_run`. The work buffer needs `work_len` values plus one value for each junction and each pipe for the trapezoidal step.
- **Result:** The heads, flows and tank levels for every step, in your arrays. The function returns the status code. The arrays change only on success.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `curves` is not valid (the counts do not match the tanks or the values, or a curve does not cover the level limits), or an error of `eps_run`. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Method:** The Euler or Heun level step on the extended period run. These functions take plain numbers only; there is no uncertain form.

### `inp_counts`

- **In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

- **Call:** `int32_t rm_fluidnetwork_inp_counts(const uint8_t *text, size_t text_len, RmInpCounts *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_inp_counts_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `const uint8_t *` | - | the file content as UTF-8 text. | It is not a path. |
| `text_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `out` | `RmInpCounts *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The number of junctions, reservoirs, tanks and pipes. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: A section header is bad, or a data line comes before any section. It does not check the numbers. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** It scans the lines of the core sections and counts the data lines.

### `inp_read`

- **In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

- **Call:** `int32_t rm_fluidnetwork_inp_read(const uint8_t *text, size_t text_len, RmInpTables tables, RmInpOptions *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_inp_read_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `const uint8_t *` | - | the file content as UTF-8 text. | - |
| `text_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `tables` | `RmInpTables` | - | buffers that you own, with the lengths that `inp_counts` gave. | Every number in the file must be finite in the number type. |
| `out` | `RmInpOptions *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The ids, junctions, reservoirs, tanks and pipes in your buffers, with the flow unit and the loss formula of the file. The numbers are not converted. The default flow unit is gallons per minute. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: A buffer has the wrong length, or the file has a format error. After an error the buffers can hold partial values. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** It reads the lines of each section in turn and fills the buffers.

### `flow_unit_factor`

- **In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

- **Call:** `int32_t rm_fluidnetwork_flow_unit_factor(int32_t units, double *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_flow_unit_factor_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `units` | `int32_t` | - | the flow unit that `inp_read` returned (for example gallons per minute or litres per second). | - |
| `out` | `double *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The factor. Multiply a file flow by it to get m^3/s. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: It never fails. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
double out;
int32_t code = rm_fluidnetwork_flow_unit_factor(1, &out, NULL);
printf("code %d factor %.15g\n", code, out);
```

```text
code 0 factor 6.30901964e-05
```
- **Method:** A fixed table of exact unit definitions.

### `work_len`

- **In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

- **Call:** `int32_t rm_fluidnetwork_work_len(size_t junctions, size_t pipes, size_t *out, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_work_len_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `junctions` | `size_t` | - | the number of junctions. | A count, 0 or more. |
| `pipes` | `size_t` | - | the number of pipes. | A count, 0 or more. Keep both counts small enough that the result fits in the integer type. |
| `out` | `size_t *` | - | Result pointer. | It must not be NULL. The caller owns the memory. The function writes it only on success. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The length of the work buffer, as a count of values. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: It never fails. It does not check the counts. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:**

```c
size_t out;
int32_t code = rm_fluidnetwork_work_len(3, 4, &out, NULL);
printf("code %d length %zu\n", code, out);
```

```text
code 0 length 20
```
- **Method:** The number of junctions squared, plus the number of junctions, plus two times the number of pipes.

### `check_slices`

- **In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

- **Call:** `int32_t rm_fluidnetwork_check_slices(RmNetwork net, const double *work, size_t work_len, const double *heads, size_t heads_len, const double *flows, size_t flows_len, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_check_slices_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `net` | `RmNetwork` | - | the network. | Only the counts of junctions and pipes are used. |
| `work` | `const double *` | - | the work buffer. | It holds at least `work_len` values. A longer buffer is fine. |
| `work_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `heads` | `const double *` | - | one value for each junction. | Fixed-head nodes are not counted. |
| `heads_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `flows` | `const double *` | - | one value for each pipe. | Closed pipes are counted. |
| `flows_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** Nothing, when all sizes are right. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: `work` is shorter than `work_len`, `heads` does not have one value for each junction, or `flows` does not have one value for each pipe. It checks them in this order. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** It compares the lengths of the buffers with the counts of the network.

### `ldlt_solve`

- **In plain words:** Solves a set of linear equations with a symmetric matrix. The answer replaces the right-hand side.

- **Call:** `int32_t rm_fluidnetwork_ldlt_solve(double *a, size_t a_len, double *b, size_t b_len, RmSlice_u8 scratch, RmFluidnetworkErrorDetail *detail);` The twin `rm_fluidnetwork_ldlt_solve_f32` has the same arguments with `float` in place of `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double *` | - | A value or record that the call needs. | The type is in the Call line. |
| `a_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `b` | `double *` | - | A value or record that the call needs. | The type is in the Call line. |
| `b_len` | `size_t` | - | A value or record that the call needs. | The type is in the Call line. |
| `scratch` | `RmSlice_u8` | - | A value or record that the call needs. | The type is in the Call line. |
| `detail` | `RmFluidnetworkErrorDetail *` | - | Error detail. | It may be NULL. The caller owns the memory. |

- **Result:** The solution, written over `b`. The function returns the status code. The value goes to `out`.
- **Errors:** the return value is not `RM_FLUIDNETWORK_OK`. Cause: The matrix is not positive definite or a length is wrong. Correct the input at the position that `detail` names. A NULL pointer gives `RM_FLUIDNETWORK_NULL_POINTER`.
- **Example:** none yet. This function needs lists that the caller builds.
- **Method:** The LDL^T factorisation.

## Numbers with an uncertainty

The optional header `ricemath_fluid_network_uncertain.h` includes the plain header and adds a measured form of each function that has an uncertain form in Rust. For `rm_fluidnetwork_<name>` the measured calls are `rm_fluid_network_<name>_u` and `rm_fluid_network_<name>_f32_u`. The plain header and the plain calls do not change.

The measured call keeps the argument order of the plain call. Each real input becomes a measured pair, `rm_measured` (`value` then `std_dev`, `double`) or `rm_measured_f32` (`float`). A call with one output writes one `rm_measured_out` (`value`, `std_dev`, `note`). A call with two or three outputs writes a result structure, `rm_fluid_network_result2` or `rm_fluid_network_result3`, with one `rm_measured_out` for each output in plain output order (`first`, `second`, `third`); the `_f32` types hold `float`. The optional error detail stays last.

| Plain call | Measured call |
|---|---|
| `rm_fluidnetwork_reynolds(q, diameter, viscosity, &out, &detail)` | `rm_fluid_network_reynolds_u(q, diameter, viscosity, &out, &detail)` |
| `rm_fluidnetwork_emitter_flow(c, n, p, &out, &detail)` with `double out[2]` | `rm_fluid_network_emitter_flow_u(c, n, p, &out, &detail)` with `rm_fluid_network_result2 out` |

The value of each output is the value of the plain call, bit for bit, in the same precision. A `std_dev` of 0 means an exact input; when every input is exact, every `std_dev` of the output is 0.

Units: each `value` and each `std_dev` uses the unit of the plain argument, and the `std_dev` of an output uses the unit of its value. A `std_dev` is a difference, not a level, so it has no offset. For a temperature, a `std_dev` of 1 is one kelvin or one degree Celsius: use a difference in the unit of the input, never an absolute temperature.

Inspect `note` after every call that returns a measured output. A call with a note still returns 0. Note 0 means nothing to report. Else the low byte is the kind (`RM_FLUID_NETWORK_NOTE_NEAR_LIMIT` 1 or `RM_FLUID_NETWORK_NOTE_UNAVAILABLE` 2) and `note / 256` is the one-based position of the input that causes it. With `near_limit` an input limit or a corner is within two standard deviations, and the value and the `std_dev` are valid. With `unavailable` the value and the `std_dev` of that one output are NaN and the other outputs are valid. `rm_fluid_network_note_text(note)` returns a static text.

A negative, infinite or NaN `std_dev` returns kind `INVALID_INPUT` with the field `std_dev`. A nominal value that the plain call rejects returns the same error as the plain call. A NULL `out` returns `NULL_POINTER` with the field `out`. A jump that leaves no available output returns `NO_VALUE`. On any error the output does not change.

The program `capi/examples/measured.c` calls both forms of `reynolds` and prints the results.

```c
rm_measured_out out;
if (rm_fluid_network_reynolds_u(q, diameter, viscosity, &out, NULL) == 0) {
    printf("%s\n", rm_fluid_network_note_text(out.note));
}
```

<!-- expected output of capi/examples/measured.c -->
```text
plain  3.183099e+05
value  3.183099e+05
sd     5.513e+03
note   none
```

### The lower-level form

The optional header `ricemath_fluid_network_uncertain.h` declares a `_propagate` and a `_propagate_f32` form of each function that has an uncertain form in Rust. The arguments are `const double *value` and `const double *std_dev` (the real inputs in plain-call order), an optional row-major `const double *corr` (`NULL` means independent inputs), `out_value`, `out_std_dev` and `out_note` (one element for each output), an optional row-major `out_grad` (one row for each output, one column for each input, exact inputs included) and the optional error detail. Read each `out_note` after the call: a note is not an error. A negative, infinite or NaN `std_dev` returns kind `INVALID_INPUT` with the field `std_dev`. On any error no output buffer changes.

## Errors

Every function returns an `int32_t` code. The low byte is the kind: `RM_FLUIDNETWORK_OK` (0), `INVALID_INPUT` (1), `SINGULAR` (2), `NO_CONVERGENCE` (3), `NO_VALUE` (4), `PARSE` (5), `NULL_POINTER` (6), `PANIC` (7), `UNKNOWN_ERROR` (8). The upper bits hold the zero-based argument position plus one, so the position is `code / 256 - 1` when `code >= 256`. `rm_fluidnetwork_error_kind(code)` returns the kind and `rm_fluidnetwork_error_kind_name(code)` returns a static name string.

The last argument is a `RmFluidnetworkErrorDetail *`. It may be `NULL`. On failure it holds `code`, `field` and `reason` (null-terminated texts), and the numbers `expected`, `found`, `index`, `expected_value` and `found_value`. The bits of `set` mark which numbers are valid. On success the detail is zeroed after the outputs are written. On failure the outputs stay unchanged.

## Accuracy

- The tests compare the results of the C library with the Rust functions, bit by bit. No result differs.
- This does not prove accuracy for real networks. Check the model and the results before use.

The batch functions are in the Rust library only.
Not in this language: batch_kernel, force_scalar_kernel, reynolds_batch, minor_loss_batch

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-network/blob/main/CHANGELOG.md).

- **Unreleased:** the C library with 71 functions, a header, error codes and error details. It has no package registry. Build it from a checkout.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-network/issues).

## Technical notes

`capi/include/ricemath_fluidnetwork.h` is generated by `python3 -I tools/gen_capi.py`. Do not edit it by hand. The gate runs `tools/gen_capi.py --check` and compares the header names with the exported symbols.

The gate builds `capi/examples/example.c` against the static and the shared library and compares its output with the Quick start block.

The gate builds `capi/examples/measured.c` and compares its output with the Numbers with an uncertainty block.

### Measured record forms reserved for a separate C task

- `pipe_loss_u`: not exported, the C form comes with its own task.
- `tank_volume_u`: not exported, the C form comes with its own task.
- `tank_step_u`: not exported, the C form comes with its own task.
- `tank_fill_time_u`: not exported, the C form comes with its own task.
- `tank_event_time_lin_u`: not exported, the C form comes with its own task.
- `event_step_u`: not exported, the C form comes with its own task.
- `tank_area_u`: not exported, the C form comes with its own task.
- `pump_curve_three_points_u`: not exported, the C form comes with its own task.
- `node_mix_u`: not exported, the C form comes with its own task.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
