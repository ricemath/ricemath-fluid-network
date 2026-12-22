# ricemath-fluid-network for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/bl <<cut 1539 chars by kit>>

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


KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 8075 bytes)
