# ricemath-fluid-network for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

## What the library does

This library calculates how water moves in a network of pipes. It gives heads, flows, head losses and tank levels. A head is the energy of the water, written as a height in m. The R package is named `ricemathfluidnetwork`.

## Install

You need R 4.0 or later, a C compiler and the C library of this project.

1. Get the C archive for your system from the [releases page](https://github.com/ricemath/ricemath-fluid-network/releases) and extract it. You can also build it from the source with `cargo build --release -p ricemath-fluid-network-capi`.
2. Set two variables: the folder of the header and the full path of the static library.
3. Install the package from the `r` folder of the source.

```sh
export RICEMATH_FLUIDNETWORK_INCLUDE="$PWD/capi/include"
export RICEMATH_FLUIDNETWORK_STATIC="$PWD/target/release/libricemath_fluid_network_capi.a"
R CMD INSTALL r
```

These commands are for Linux.

## Example

<!-- r example -->
```r
library(ricemathfluidnetwork)

# One reservoir at 50 m head feeds one junction that takes 0.05 m^3/s.
junctions <- data.frame(elevation = 10, demand = 0.05)
reservoirs <- 50
pipes <- data.frame(start = 2, end = 1, length = 1000, diameter = 0.3,
                    roughness = 130, minor_loss = 0, open = 1)

answer <- gga_solve(junctions, reservoirs, pipes)
cat("head (m):", round(answer$heads, 3), "\n")
cat("flow (m^3/s):", round(answer$flows, 3), "\n")
```

Output:

```text
head (m): 48.218
flow (m^3/s): 0.05
```

## How to read an error

A call that the library rejects stops with an R error. Your R session goes on. The error has the class `ricemath_error`. It has the field `kind` (for example `invalid_input`) and the field `field` (the name of the bad input).

```r
result <- tryCatch(reynolds(0.05, -1, 1e-6), ricemath_error = function(e) e)
result$kind   # "invalid_input"
result$field  # "diameter"
```

## Tables and numbers

- R numbers are double precision. The package has no single precision functions.
- Nodes have numbers from 1. The junctions come first. Then come the reservoirs, then the tanks.
- A junction table has the columns `elevation` (m) and `demand` (m^3/s).
- A pipe table has the columns `start`, `end`, `length` (m), `diameter` (m), `roughness`, `minor_loss` and `open` (1 or 0).
- A tank is a list with `elevation`, `init_level`, `min_level`, `max_level` and `diameter`, all in m.
- A tank curve has the columns `level` (m) and `volume` (m^3).
- `law` is `"hazen_williams"`, `"darcy_weisbach"` or `"manning"`.

## Uncertain inputs

A plain call takes plain numbers and does not change. A measured call passes an object of the class `uncertain` (or a class with the methods `nominal()` and `std_dev()`) in place of a number. Both calls use the same argument order:

```r
plain <- reynolds(0.05, 0.2, 1e-6)
measured <- reynolds(0.05, diameter, 1e-6)  # diameter has nominal 0.2 and std_dev 0.002
```

| Plain call | Measured call |
|---|---|
| `reynolds(0.05, 0.2, 1e-6)` returns a number. | `reynolds(0.05, diameter, 1e-6)` returns a value of the class of `diameter`. |

- **Order:** a measured input stands at the place of its plain number.
- **Units:** `std_dev` uses the unit of its input. For a temperature, it is a temperature difference.
- **Exact inputs:** a `std_dev` of 0, or a plain number, is an exact input.
- **Shared inputs:** one object used in two calls keeps its correlation, so the difference of two results has the std_dev of the combined derivative.
- **Warnings:** near a corner or an input limit, the call returns the result and signals a warning of class `near_limit`. At a point where the native function gives an error, the call stops with the error class of the binding and the input name. A `std_dev` that is negative, infinite or NaN stops with an error that names `std_dev`.
- **Unavailable outputs:** in a result with more than one field, an output that has no defined value is `NA`, and `unavailable()` gives the reason.
- Plain calls do not load any uncertainty package.

The guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md) has a worked example, warnings, unavailable outputs and linked inputs.

## Functions

### hazen_williams_resistance

R call: `hazen_williams_resistance(length, diameter, c)`

**In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

**Inputs:**
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `c`: Hazen-Williams roughness number, no unit. Finite and more than 0.

**Result:** The resistance `r`, so that the loss is `r` times the flow to a power.

### hazen_williams_loss

R call: `hazen_williams_loss(q, length, diameter, c)`

**In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

**Inputs:**
- `q`: flow in m^3/s. Finite. A negative value means the water flows the other way.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0. Do not give mm.
- `c`: Hazen-Williams roughness number, no unit. Finite and more than 0.

**Result:** A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope (never below 0).

### reynolds

R call: `reynolds(q, diameter, viscosity)`

**In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

**Inputs:**
- `q`: flow in m^3/s. Finite. The sign is ignored.
- `diameter`: inside diameter in m. Finite and more than 0.
- `viscosity`: kinematic viscosity of the water in m^2/s. Finite and more than 0. Do not give dynamic viscosity.

**Result:** The Reynolds number, no unit.

### darcy_friction_factor

R call: `darcy_friction_factor(re, rel_roughness)`

**In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

**Inputs:**
- `re`: Reynolds number, no unit. Finite and more than 0.
- `rel_roughness`: wall roughness divided by diameter, no unit. Finite and 0 or more. Do not give the roughness in m.

**Result:** The Darcy friction factor, no unit.

### darcy_weisbach_loss

R call: `darcy_weisbach_loss(q, length, diameter, roughness, viscosity)`

**In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `roughness`: wall roughness in m. Finite and 0 or more. Do not give mm or a relative value.
- `viscosity`: kinematic viscosity in m^2/s. Finite and more than 0.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

### manning_loss

R call: `manning_loss(q, length, diameter, n)`

**In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `n`: Manning roughness in s/m^(1/3). Finite and more than 0. Do not give a Hazen-Williams C.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

### minor_loss

R call: `minor_loss(q, diameter, k)`

**In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `diameter`: inside diameter in m. Finite and more than 0.
- `k`: loss coefficient of the fitting, no unit. Finite and 0 or more. It is not a length.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

### pipe_loss

R call: `pipe_loss(pipe, q, law = "hazen_williams", viscosity = 1e-6)`

**In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

**Inputs:**
- `law`: the law to use: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s, more than 0) or Chezy-Manning.
- `pipe`: the pipe data. `length`, `diameter` and `roughness` are finite and more than 0. `minor_loss` is finite and 0 or more. The roughness is a C value, a wall roughness in m or a Manning n, as `law` says.
- `q`: flow in m^3/s. Finite.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

### pump_curve_one_point

R call: `pump_curve_one_point(flow, head)`

**In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

**Inputs:**
- `flow`: design flow in m^3/s. Finite and more than 0.
- `head`: design head in m. Finite and more than 0.

**Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2).

### pump_curve_three_points

R call: `pump_curve_three_points(points)`

**In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

**Inputs:**
- `points`: three pairs `[flow, head]`. Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0).

**Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent.

### pump_gain

R call: `pump_gain(curve, speed, q)`

**In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

**Inputs:**
- `curve`: `[h0, r, c]` from a curve function. All values are finite. `h0` is more than 0, `r` is 0 or more and `c` is more than 0.
- `speed`: speed as a ratio of the full speed (1 is full speed), no unit. Finite and more than 0. Do not give rpm.
- `q`: flow in m^3/s. Finite and 0 or more.

**Result:** A pair `[h, dh/dq]`: the head gain in m and its slope (never above 0).

### emitter_flow

R call: `emitter_flow(coefficient, exponent, pressure)`

**In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

**Inputs:**
- `coefficient`: flow in m^3/s at 1 m of pressure head. Finite and 0 or more.
- `exponent`: power of the pressure, no unit. Finite and more than 0.
- `pressure`: pressure head in m. Finite. Do not give Pa.

**Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0.

### pressure_demand

R call: `pressure_demand(required, p_min, p_required, pressure, exponent)`

**In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

**Inputs:**
- `required`: full demand in m^3/s. Finite and 0 or more.
- `p_min`: pressure head in m at or below which the flow is 0. Finite.
- `p_required`: pressure head in m at or above which the flow is the full demand. Finite and more than `p_min`.
- `pressure`: the pressure head in m. Finite. It is the fourth argument.
- `exponent`: power for the range between the two limits, no unit. Finite and more than 0.

**Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope.

### tank_area

R call: `tank_area(tank)`

**In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

**Inputs:**
- `tank`: the tank data. Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0.

**Result:** The area in m^2.

### tank_volume

R call: `tank_volume(tank, level)`

**In plain words:** Tells you how much water a round tank holds at a given level.

**Inputs:**
- `tank`: the tank data, as for `tank_area`.
- `level`: water depth above the tank bottom in m. Finite and from `min_level` to `max_level`.

**Result:** The volume in m^3.

### tank_step

R call: `tank_step(tank, level, inflow, dt)`

**In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

**Inputs:**
- `tank`: the tank data, as for `tank_area`.
- `level`: the present depth in m. Finite and from `min_level` to `max_level`.
- `inflow`: net flow into the tank in m^3/s. Finite. A negative value means the tank drains.
- `dt`: time step in s. Finite and more than 0.

**Result:** The new level in m. It stays between `min_level` and `max_level`.

### pattern_factor

R call: `pattern_factor(factors, step, time)`

**In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

**Inputs:**
- `factors`: the pattern, one or more values with no unit. Each value is finite and 0 or more.
- `step`: the time that one value lasts, in s. Finite and more than 0.
- `time`: the time in s. Finite and 0 or more.

**Result:** The multiplier, no unit.

### gga_solve

R call: `gga_solve(junctions, fixed, pipes, law = "hazen_williams", viscosity = 1e-6, loss = NULL, tolerance = 1e-8, max_iterations = 100)`

**In plain words:** Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known.

**Inputs:**
- `net`: the network: junctions (elevation in m, demand in m^3/s), fixed-head nodes (head in m) and pipes. All values are finite and the pipe data are valid.
- `loss`: a function that gives `[h, dh/dq]` for a pipe and a flow, for example one that calls `pipe_loss`.
- `options`: the stop rule. `tolerance` is finite and more than 0. `max_iterations` is 1 or more.
- `work`, `heads`, `flows`: buffers that you own. `work` holds at least `work_len` values. `heads` holds one value for each junction. `flows` holds one value for each pipe.

**Result:** The heads in m and the flows in m^3/s in your buffers, with the number of rounds and the last change.

### eps_run

R call: `eps_run(junctions, reservoirs, tanks, pipes, pattern, pattern_step, hydraulic_step, steps, law = "hazen_williams", viscosity = 1e-6, tolerance = 1e-8, max_iterations = 100)`

**In plain words:** Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling.

**Inputs:**
- `model`: the network, the tanks, the demand pattern and the steps. Times in s, levels and heads in m, flows in m^3/s.
- `hydraulic_step` (in the model): length of one step in s. Finite and more than 0.
- `pattern_step` (in the model): length of one pattern value in s. Finite and more than 0.
- `steps` (in the model): number of steps. 1 or more. The pattern is not empty and has values of 0 or more.
- `options`: as for `gga_solve`.
- Buffers and result arrays that you own, with the sizes that the types `EpsBuffers` and `EpsResults` say.

**Result:** The heads, flows and tank levels for every step, in your arrays.

### eps_run_curve_euler

R call: `eps_run_curve_euler(junctions, reservoirs, tanks, pipes, curves, pattern, pattern_step, hydraulic_step, steps, law = "hazen_williams", viscosity = 1e-6, tolerance = 1e-8, max_iterations = 100))`

**In plain words:** Runs a network through time like `eps_run`, but each tank can have a table of level and volume. The level moves with the explicit Euler level step.

**Inputs:**
- `curves`: a list with one table for each tank. Each table has the columns `level` (m) and `volume` (m^3). An empty table gives a round tank.
- The other arguments: as for `eps_run`.

**Result:** The heads, flows and tank levels for every step, as for `eps_run`.

**Errors:** A curve that does not cover the tank limits gives an error of class `ricemath_error`.

### eps_run_curve_trap

R call: `eps_run_curve_trap(junctions, reservoirs, tanks, pipes, curves, pattern, pattern_step, hydraulic_step, steps, law = "hazen_williams", viscosity = 1e-6, tolerance = 1e-8, max_iterations = 100))`

**In plain words:** Runs a network through time like `eps_run`, but each tank can have a table of level and volume. The level moves with the trapezoidal level step.

**Inputs:**
- `curves`: a list with one table for each tank. Each table has the columns `level` (m) and `volume` (m^3). An empty table gives a round tank.
- The other arguments: as for `eps_run`.

**Result:** The heads, flows and tank levels for every step, as for `eps_run`.

**Errors:** A curve that does not cover the tank limits gives an error of class `ricemath_error`.

### inp_counts

R call: `inp_counts(text)`

**In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

**Inputs:**
- `text`: the file content as UTF-8 text. It is not a path.

**Result:** The number of junctions, reservoirs, tanks and pipes.

### inp_read

R call: `inp_read(text)`

**In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

**Inputs:**
- `text`: the file content as UTF-8 text.
- `tables`: buffers that you own, with the lengths that `inp_counts` gave. Every number in the file must be finite in the number type.

**Result:** The ids, junctions, reservoirs, tanks and pipes in your buffers, with the flow unit and the loss formula of the file. The numbers are not converted. The default flow unit is gallons per minute.

### flow_unit_factor

R call: `flow_unit_factor(units)`

**In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

**Inputs:**
- `units`: the flow unit that `inp_read` returned (for example gallons per minute or litres per second).

**Result:** The factor. Multiply a file flow by it to get m^3/s.

### work_len

R call: `work_len(junctions, pipes)`

**In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

**Inputs:**
- `junctions`: the number of junctions. A count, 0 or more.
- `pipes`: the number of pipes. A count, 0 or more. Keep both counts small enough that the result fits in the integer type.

**Result:** The length of the work buffer, as a count of values.

### check_slices

R call: `check_slices(junctions, fixed, pipes, work_len, heads_len, flows_len)`

**In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

**Inputs:**
- `net`: the network. Only the counts of junctions and pipes are used.
- `work`: the work buffer. It holds at least `work_len` values. A longer buffer is fine.
- `heads`: one value for each junction. Fixed-head nodes are not counted.
- `flows`: one value for each pipe. Closed pipes are counted.

**Result:** Nothing, when all sizes are right.

### Other calls

- `colebrook_friction_factor(re, rel_roughness)`. Inputs: `re` (Reynolds number, no unit), `rel_roughness` (roughness divided by diameter, no unit). Result: the Colebrook friction factor and its slope `df/dRe`.
- `churchill_friction_factor(re, rel_roughness)`. Inputs: `re`, `rel_roughness` (no unit). Result: the Churchill friction factor, no unit.
- `haaland_friction_factor(re, rel_roughness)`. Inputs: `re`, `rel_roughness` (no unit). Result: the Haaland friction factor, no unit.
- `version()`. No inputs. Result: the version of the C library.
- `pump_flow_at_head(curve, speed, head)`. Inputs: `curve` (`c(h0, r, c)` of a pump curve), `speed` (relative speed, no unit), `head` (m). Result: the flow in m^3/s and its slope.
- `tank_fill_time(tank, level, inflow)`. Inputs: `tank`, `level` (m), `inflow` (m^3/s, negative when the tank drains). Result: the time in s until the tank is full or empty.
- `curve_tank_volume(curve, level)`. Inputs: `curve` (table of `level` in m and `volume` in m^3), `level` (m). Result: the volume in m^3.
- `curve_tank_level(curve, volume)`. Inputs: `curve`, `volume` (m^3). Result: the level in m.
- `curve_tank_fill_time(curve, level, inflow)`. Inputs: `curve`, `level` (m), `inflow` (m^3/s). Result: the time in s until the tank is full or empty.
- `curve_tank_step(curve, level, inflow, dt)`. Inputs: `curve`, `level` (m), `inflow` (m^3/s), `dt` (s). Result: the new level in m.
- `ldlt_solve(a, b)`. Inputs: `a` (a symmetric matrix), `b` (the right side). Result: the solution `x` of `a x = b`.

Not in this language: batch_kernel, minor_loss_batch, reynolds_batch, force_scalar_kernel

## Release notes

The newest entry is first. Only changes that an R user can see are listed.

- **Unreleased:** The first R package is in the `r/` folder. It is not on CRAN. Install it from the source.

## Source

The [source folder](https://github.com/ricemath/ricemath-fluid-network/tree/main/r) holds the package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### Controls and sparse systems

`controls_apply_time(elevations, fixed, simple, rules, time, links, previous = NULL)`
applies time controls. `previous = NULL` selects the first step.
`controls_apply_pressure(elevations, fixed, simple, rules, heads, links)` applies
pressure and head controls. `controls_apply_rules(elevations, fixed, simple, rules,
heads, time, links)` evaluates rules against the input link states.
All three return `list(changed = TRUE/FALSE, links = numeric_vector)` and keep inputs
unchanged. Heads and elevations are in m; time is in s. Links are flat open (0 or 1),
setting pairs. Simple controls and rules use the C flat record encoding described in
[the controls method](../docs/expansion/x30-pumps-and-valves-in-the-solv.md#flat-encoding-of-controls),
including zero-based node and link indices. Invalid records or lengths raise
`ricemath_error`. Work storage is allocated for each call.

`sparse_pcg_solve(row_ptr, col, val, b, x = numeric(length(b)), tolerance = 1e-10,
max_iterations = 100)` solves a symmetric positive definite system in CSR form.
`row_ptr` and `col` are zero-based whole-number indices; both matrix triangles must
be present. `x` is the initial guess. The result is `list(x = solution, iterations = count)`.
The input guess is unchanged, including on failure. Invalid systems raise
`ricemath_error`; fractional indices are rejected before native conversion.
