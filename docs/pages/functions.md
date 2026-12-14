# ricemath-fluid-network

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library calculates how water moves in a network of pipes. Think of the water pipes of a town, a factory or a building. The library tells you how much water flows in each pipe. It also tells you how much pressure is left at each tap. Engineers use it to check a pipe plan before they build it. Developers use it to put these calculations in their own programs. For example, you give it a pipe that is 100 m long and 0.2 m wide, and a flow of 0.05 m^3/s. It tells you how much pressure the water loses in that pipe.

## Words to know

- **Head:** the energy of the water, written as a height of water in m.
- **Head loss:** the head that the water loses by friction in a pipe or a fitting.
- **Pressure head:** the water pressure, written as a height of water in m.
- **Flow:** the volume of water that passes a point each second, in m^3/s.
- **Junction:** a point where pipes meet and where water can leave the network.
- **Fixed-head node:** a point with a known head, such as a lake or a big tank.
- **Demand:** the flow that leaves the network at a junction.
- **Roughness:** how rough the wall of a pipe is. A rough wall gives more friction.
- **Reynolds number:** a number with no unit. It tells if the flow is smooth or turbulent.
- **Turbulent:** a flow that swirls and mixes. It is not a smooth flow.
- **Viscosity:** how thick a liquid is. Honey has a high viscosity.
- **Minor loss:** the head loss in a bend, a valve or another fitting.
- **Pump curve:** the head that a pump adds at each flow.
- **Pattern:** a list of numbers that repeats and scales the demand over time.
- **Slope:** how fast a result changes when the input changes. Solvers use it to improve their guess.

## Pipe losses

A pipe loses head when water flows in it. Each function here gives the loss `h` in m and its slope `dh/dq`. The slope tells how fast the loss grows when the flow grows.

### hazen_williams_resistance

**In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

**Inputs:**
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `c`: Hazen-Williams roughness number, no unit. Finite and more than 0.

**Result:** The resistance `r`, so that the loss is `r` times the flow to a power.

**It fails when:** `length`, `diameter` or `c` is not finite or is not more than 0. It also fails when the result is too large for the number type (this can happen in `f32` for a very small pipe).

**Method:** One formula with the Hazen-Williams constant and the pipe size.

### hazen_williams_loss

**In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

**Inputs:**
- `q`: flow in m^3/s. Finite. A negative value means the water flows the other way.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0. Do not give mm.
- `c`: Hazen-Williams roughness number, no unit. Finite and more than 0.

**Result:** A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope (never below 0).

**It fails when:** `q` is not finite. It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite in the number type.

**Method:** The Hazen-Williams power law of the flow, with its exact slope.

### reynolds

**In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

**Inputs:**
- `q`: flow in m^3/s. Finite. The sign is ignored.
- `diameter`: inside diameter in m. Finite and more than 0.
- `viscosity`: kinematic viscosity of the water in m^2/s. Finite and more than 0. Do not give dynamic viscosity.

**Result:** The Reynolds number, no unit.

**It fails when:** `q` is not finite. It also fails when `diameter` or `viscosity` is not finite or is not more than 0, or when the result is not finite.

**Method:** Flow speed times diameter, divided by the viscosity.

### darcy_friction_factor

**In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

**Inputs:**
- `re`: Reynolds number, no unit. Finite and more than 0.
- `rel_roughness`: wall roughness divided by diameter, no unit. Finite and 0 or more. Do not give the roughness in m.

**Result:** The Darcy friction factor, no unit.

**It fails when:** `re` is not finite or is not more than 0. It also fails when `rel_roughness` is not finite or is below 0, or when the result is not finite.

**Method:** A straight formula for smooth flow, the Swamee-Jain formula for turbulent flow, and a smooth blend between them.

### darcy_weisbach_loss

**In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `roughness`: wall roughness in m. Finite and 0 or more. Do not give mm or a relative value.
- `viscosity`: kinematic viscosity in m^2/s. Finite and more than 0.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

**It fails when:** `q` is not finite. It also fails when `length`, `diameter` or `viscosity` is not finite or is not more than 0, when `roughness` is not finite or is below 0, or when a result is not finite.

**Method:** The Darcy-Weisbach formula with the friction factor of `darcy_friction_factor`.

### manning_loss

**In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `n`: Manning roughness in s/m^(1/3). Finite and more than 0. Do not give a Hazen-Williams C.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

**It fails when:** `q` is not finite. It also fails when `length`, `diameter` or `n` is not finite or is not more than 0, or when a result is not finite.

**Method:** The Manning formula for a pipe that is full.

### minor_loss

**In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `diameter`: inside diameter in m. Finite and more than 0.
- `k`: loss coefficient of the fitting, no unit. Finite and 0 or more. It is not a length.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

**It fails when:** `q` is not finite. It also fails when `diameter` is not finite or is not more than 0, when `k` is not finite or is below 0, or when a result is not finite.

**Method:** The loss is `k` times the velocity head of the flow.

### pipe_loss

**In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

**Inputs:**
- `law`: the law to use: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s, more than 0) or Chezy-Manning.
- `pipe`: the pipe data. `length`, `diameter` and `roughness` are finite and more than 0. `minor_loss` is finite and 0 or more. The roughness is a C value, a wall roughness in m or a Manning n, as `law` says.
- `q`: flow in m^3/s. Finite.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

**It fails when:** The viscosity of the law is not finite or is not more than 0. It also fails when the pipe data are out of range, when `q` is not finite, or when a result is not finite.

**Method:** The chosen law gives the main loss. The loss of the fittings is added when `minor_loss` is more than 0.

## Pumps

A pump adds head to the water. A pump curve tells how much head the pump adds at each flow.

### pump_curve_one_point

**In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

**Inputs:**
- `flow`: design flow in m^3/s. Finite and more than 0.
- `head`: design head in m. Finite and more than 0.

**Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2).

**It fails when:** `flow` or `head` is not finite or is not more than 0. It also fails when a result is not finite.

**Method:** The head at no flow is 4/3 of the design head. The head falls to 0 at twice the design flow.

### pump_curve_three_points

**In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

**Inputs:**
- `points`: three pairs `[flow, head]`. Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0).

**Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent.

**It fails when:** A value is not finite, the first flow is not 0, the flows do not rise, or the heads do not fall. It also fails when `r` or `c` is not finite.

**Method:** It solves for the drop factor and the exponent so that the curve goes through the three points.

### pump_gain

**In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

**Inputs:**
- `curve`: `[h0, r, c]` from a curve function. All values are finite. `h0` is more than 0, `r` is 0 or more and `c` is more than 0.
- `speed`: speed as a ratio of the full speed (1 is full speed), no unit. Finite and more than 0. Do not give rpm.
- `q`: flow in m^3/s. Finite and 0 or more.

**Result:** A pair `[h, dh/dq]`: the head gain in m and its slope (never above 0).

**It fails when:** `curve`, `speed` or `q` is out of range. It also fails when a result is not finite (the slope at no flow when `c` is below 1).

**Method:** The curve at full speed, scaled with the pump affinity laws.

## Demand

Demand is the water that leaves the network at a node. These functions find the demand from the pressure head.

### emitter_flow

**In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

**Inputs:**
- `coefficient`: flow in m^3/s at 1 m of pressure head. Finite and 0 or more.
- `exponent`: power of the pressure, no unit. Finite and more than 0.
- `pressure`: pressure head in m. Finite. Do not give Pa.

**Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0.

**It fails when:** `coefficient` is not finite or is below 0. It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite.

**Method:** A power law of the pressure head.

### pressure_demand

**In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

**Inputs:**
- `required`: full demand in m^3/s. Finite and 0 or more.
- `p_min`: pressure head in m at or below which the flow is 0. Finite.
- `p_required`: pressure head in m at or above which the flow is the full demand. Finite and more than `p_min`.
- `pressure`: the pressure head in m. Finite. It is the fourth argument.
- `exponent`: power for the range between the two limits, no unit. Finite and more than 0.

**Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope.

**It fails when:** `required` is not finite or is below 0. It also fails when a pressure is not finite, when `p_required` is not more than `p_min`, when `exponent` is not finite or is not more than 0, or when a result is not finite.

**Method:** Between the two limits the flow is the full demand times a power of the share of the pressure range.

## Tanks and patterns

A tank stores water. A pattern is a list of numbers that repeats and changes the demand over time.

### tank_area

**In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

**Inputs:**
- `tank`: the tank data. Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0.

**Result:** The area in m^2.

**It fails when:** A field of the tank is out of range. It also fails when the area is not finite.

**Method:** Pi times the diameter squared, divided by 4.

### tank_volume

**In plain words:** Tells you how much water a round tank holds at a given level.

**Inputs:**
- `tank`: the tank data, as for `tank_area`.
- `level`: water depth above the tank bottom in m. Finite and from `min_level` to `max_level`.

**Result:** The volume in m^3.

**It fails when:** A field of the tank is out of range. It also fails when `level` is not finite or is outside the limits, or when the volume is not finite.

**Method:** The area times the level.

### tank_step

**In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

**Inputs:**
- `tank`: the tank data, as for `tank_area`.
- `level`: the present depth in m. Finite and from `min_level` to `max_level`.
- `inflow`: net flow into the tank in m^3/s. Finite. A negative value means the tank drains.
- `dt`: time step in s. Finite and more than 0.

**Result:** The new level in m. It stays between `min_level` and `max_level`.

**It fails when:** A field of the tank is out of range or `level` is out of range. It also fails when `inflow` is not finite, when `dt` is not finite or is not more than 0, or when the level is not finite.

**Method:** The level changes by the inflow times `dt`, divided by the area. Then the level is cut to the limits.

### pattern_factor

**In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

**Inputs:**
- `factors`: the pattern, one or more values with no unit. Each value is finite and 0 or more.
- `step`: the time that one value lasts, in s. Finite and more than 0.
- `time`: the time in s. Finite and 0 or more.

**Result:** The multiplier, no unit.

**It fails when:** `factors` is empty or holds a bad value. It also fails when `step` is not finite or is not more than 0, when `time` is not finite or is below 0, or when the result is not finite.

**Method:** It counts how many steps have passed and takes that value of the list. The list starts again at its end.

## Network solves

These functions find the flows and heads in a whole network of pipes. You give the buffers. The library does not allocate memory.

### gga_solve

**In plain words:** Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known.

**Inputs:**
- `net`: the network: junctions (elevation in m, demand in m^3/s), fixed-head nodes (head in m) and pipes. All values are finite and the pipe data are valid.
- `loss`: a function that gives `[h, dh/dq]` for a pipe and a flow, for example one that calls `pipe_loss`.
- `options`: the stop rule. `tolerance` is finite and more than 0. `max_iterations` is 1 or more.
- `work`, `heads`, `flows`: buffers that you own. `work` holds at least `work_len` values. `heads` holds one value for each junction. `flows` holds one value for each pipe.

**Result:** The heads in m and the flows in m^3/s in your buffers, with the number of rounds and the last change.

**It fails when:** The network, the options or the buffer sizes are not valid. It also fails when a junction has no path of open pipes to a fixed-head node, when the solve does not settle within `max_iterations`, when a result is not finite, or when `loss` fails.

**Method:** The global gradient method: it guesses the flows and improves them in rounds until the change is small.

### eps_run

**In plain words:** Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling.

**Inputs:**
- `model`: the network, the tanks, the demand pattern and the steps. Times in s, levels and heads in m, flows in m^3/s.
- `hydraulic_step` (in the model): length of one step in s. Finite and more than 0.
- `pattern_step` (in the model): length of one pattern value in s. Finite and more than 0.
- `steps` (in the model): number of steps. 1 or more. The pattern is not empty and has values of 0 or more.
- `options`: as for `gga_solve`.
- Buffers and result arrays that you own, with the sizes that the types `EpsBuffers` and `EpsResults` say.

**Result:** The heads, flows and tank levels for every step, in your arrays.

**It fails when:** A tank, the network, the pattern, a step, `steps`, the options or a buffer length is not valid. It also fails when the solve of a step fails, or when a time, demand, tank head or inflow is not finite. After an error the arrays hold partial values.

**Method:** For each step it sets the demands from the pattern, solves the network with `gga_solve`, and moves each tank with the rule of `tank_step`.

## Reading a network file

These functions read a network from the text of an EPANET-style input file (an `.inp` file).

### inp_counts

**In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

**Inputs:**
- `text`: the file content as UTF-8 text. It is not a path.

**Result:** The number of junctions, reservoirs, tanks and pipes.

**It fails when:** A section header is bad, or a data line comes before any section. It does not check the numbers.

**Method:** It scans the lines of the core sections and counts the data lines.

### inp_read

**In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

**Inputs:**
- `text`: the file content as UTF-8 text.
- `tables`: buffers that you own, with the lengths that `inp_counts` gave. Every number in the file must be finite in the number type.

**Result:** The ids, junctions, reservoirs, tanks and pipes in your buffers, with the flow unit and the loss formula of the file. The numbers are not converted. The default flow unit is gallons per minute.

**It fails when:** A buffer has the wrong length, or the file has a format error. After an error the buffers can hold partial values.

**Method:** It reads the lines of each section in turn and fills the buffers.

### flow_unit_factor

**In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

**Inputs:**
- `units`: the flow unit that `inp_read` returned (for example gallons per minute or litres per second).

**Result:** The factor. Multiply a file flow by it to get m^3/s.

**It fails when:** It never fails.

**Method:** A fixed table of exact unit definitions.

## Buffer sizes

The solve functions use buffers that you own. These two functions help you size and check them.

### work_len

**In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

**Inputs:**
- `junctions`: the number of junctions. A count, 0 or more.
- `pipes`: the number of pipes. A count, 0 or more. Keep both counts small enough that the result fits in the integer type.

**Result:** The length of the work buffer, as a count of values.

**It fails when:** It never fails. It does not check the counts.

**Method:** The number of junctions squared, plus the number of junctions, plus two times the number of pipes.

### check_slices

**In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

**Inputs:**
- `net`: the network. Only the counts of junctions and pipes are used.
- `work`: the work buffer. It holds at least `work_len` values. A longer buffer is fine.
- `heads`: one value for each junction. Fixed-head nodes are not counted.
- `flows`: one value for each pipe. Closed pipes are counted.

**Result:** Nothing, when all sizes are right.

**It fails when:** `work` is shorter than `work_len`, `heads` does not have one value for each junction, or `flows` does not have one value for each pipe. It checks them in this order.

**Method:** It compares the lengths of the buffers with the counts of the network.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### batch_kernel

**In plain words:** Report the implementation used by the Rust batch functions.

Returns `"scalar"`. The batch functions are in the Rust library only.

### reynolds_batch

**In plain words:** Calculate a Reynolds number for each set of inputs in slices.

Pass flow, diameter and viscosity slices, and a mutable slice of `Result<T, Error>`.
All slices must have the same length. Each output has the exact scalar value or error.
A `BatchError::Length` leaves all output entries unchanged. Empty slices are valid.
Input units and rules are the same as `reynolds`. The batch functions are in the Rust library only.

### minor_loss_batch

**In plain words:** Calculate a minor loss and its flow derivative for each set of inputs in slices.

Pass flow, diameter and coefficient slices, and a mutable slice of `Result<[T; 2], Error>`.
All slices must have the same length. Each output has the exact scalar value or error.
A `BatchError::Length` leaves all output entries unchanged. Empty slices are valid.
Input units and rules are the same as `minor_loss`. The batch functions are in the Rust library only.

