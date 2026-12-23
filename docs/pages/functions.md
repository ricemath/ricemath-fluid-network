# ricemath-fluid-network

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library calculates how <abbr title="a liquid such as water, which flows and takes the shape of its container">fluid</abbr> moves in a network of pipes. It tells you the flow in each pipe and the pressure at each tap.

**What you can do with it:**
- Find the head loss of one pipe: [hazen_williams_loss](#hazen_williams_loss), [darcy_weisbach_loss](#darcy_weisbach_loss) or [manning_loss](#manning_loss).
- Check if a flow is smooth or turbulent with [reynolds](#reynolds).
- Add the loss of a bend or a valve with [minor_loss](#minor_loss).
- Describe a pump with [pump_curve_one_point](#pump_curve_one_point) and use it with [pump_gain](#pump_gain).
- Find the flows and heads of a whole network with [gga_solve](#gga_solve).
- Run a network over a day, with tanks that fill and empty, with [eps_run](#eps_run).
- Load a network from a text file with [inp_read](#inp_read).

**Who uses it:**
- Water engineers, to check a pipe plan before it is built.
- Building designers, to size the pipes and the pump of a building.
- Software developers, to put these calculations in their own programs.
- Students, to learn how a water network behaves.

**Main topics:**
- [Hydraulic head](https://en.wikipedia.org/wiki/Hydraulic_head): the energy of the water, written as a height in m.
- [Water distribution system](https://en.wikipedia.org/wiki/Water_distribution_system): the pipes, pumps and tanks that bring water to the taps.
- [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number): a number that tells if the flow is smooth or turbulent.
- [Darcy–Weisbach equation](https://en.wikipedia.org/wiki/Darcy%E2%80%93Weisbach_equation): the physics formula for friction loss in a pipe.
- [Hazen–Williams equation](https://en.wikipedia.org/wiki/Hazen%E2%80%93Williams_equation): a simple rule for the friction loss of water.
- [Centrifugal pump](https://en.wikipedia.org/wiki/Centrifugal_pump): the machine that adds head to the water.
- [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method): the way the solver improves its guess in each round.

**Example:** a pipe that is 100 m long and 0.2 m wide, with a flow of 0.05 m^3/s, loses a part of its <abbr title="the energy of the water, written as a height of water in m">head</abbr> to friction. Call [darcy_weisbach_loss](#darcy_weisbach_loss) to get that loss in m.

![The map of the function groups: losses, pumps, demand and tanks feed gga_solve, and eps_run calls it for each time step.](../images/pipe-network-map.svg)

## Words to know

- **[Head](https://en.wikipedia.org/wiki/Hydraulic_head):** the energy of the water, written as a height of water in m.
- **Head loss:** the head that the water loses by friction in a pipe or a fitting.
- **[Pressure head](https://en.wikipedia.org/wiki/Hydraulic_head):** the water pressure, written as a height of water in m.
- **[Flow](https://en.wikipedia.org/wiki/Volumetric_flow_rate):** the volume of water that passes a point each second, in m^3/s.
- **Junction:** a point where pipes meet and where water can leave the network.
- **Fixed-head node:** a point with a known head, such as a lake or a big tank.
- **Demand:** the flow that leaves the network at a junction.
- **[Roughness](https://en.wikipedia.org/wiki/Surface_roughness):** how rough the wall of a pipe is. A rough wall gives more friction.
- **[Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number):** a number with no unit. It tells if the flow is smooth or turbulent.
- **[Turbulent](https://en.wikipedia.org/wiki/Turbulence):** a flow that swirls and mixes. It is not a smooth flow.
- **[Viscosity](https://en.wikipedia.org/wiki/Viscosity):** how thick a liquid is. Honey has a high viscosity.
- **[Minor loss](https://en.wikipedia.org/wiki/Minor_losses_in_pipe_flow):** the head loss in a bend, a valve or another fitting.
- **[Pump curve](https://en.wikipedia.org/wiki/Centrifugal_pump):** the head that a pump adds at each flow.
- **Pattern:** a list of numbers that repeats and scales the demand over time.
- **[Slope](https://en.wikipedia.org/wiki/Derivative):** how fast a result changes when the input changes. Solvers use it to improve their guess.
- **[Laminar](https://en.wikipedia.org/wiki/Laminar_flow):** a smooth flow, in layers.

## How the parts fit together

- **Pipe losses** give the head loss of one pipe. [pipe_loss](#pipe_loss) picks one of [hazen_williams_loss](#hazen_williams_loss), [darcy_weisbach_loss](#darcy_weisbach_loss) or [manning_loss](#manning_loss), and adds [minor_loss](#minor_loss).
- **Pumps and demand** give head gain ([pump_gain](#pump_gain)) and flow out of a node ([emitter_flow](#emitter_flow), [pressure_demand](#pressure_demand)).
- **Tanks and patterns** give the tank level ([tank_step](#tank_step)) and the demand multiplier ([pattern_factor](#pattern_factor)).
- **Network solves** use all of these: [gga_solve](#gga_solve) for one moment, [eps_run](#eps_run) for many steps.
- **Reading a file** comes first: [inp_counts](#inp_counts), then [inp_read](#inp_read), then [flow_unit_factor](#flow_unit_factor).
- The usual order: read the file, size the buffers with [work_len](#work_len), check them with [check_slices](#check_slices), then solve.
- Use [darcy_weisbach_loss](#darcy_weisbach_loss) instead of [hazen_williams_loss](#hazen_williams_loss) when you know the wall roughness in m or when the water is not cold.

![A curve of head loss against flow, with a dashed line for the slope. The solver uses the loss and the slope in each round. Illustration, not to scale.](../images/head-loss-curve.svg)

## Pipe losses

A pipe loses head when water flows in it. Each function here gives the loss `h` in m and its slope `dh/dq`. The slope tells how fast the loss grows when the flow grows.

### hazen_williams_resistance

**In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

**More detail:** The result `r` packs length, diameter and roughness into one number. The loss is then `h = r * q^1.852`, where `q` is the flow. The method is the [Hazen–Williams equation](https://en.wikipedia.org/wiki/Hazen%E2%80%93Williams_equation), an empirical formula for water at normal temperatures. A bigger `r` means more loss for the same flow. In `f32` a very small pipe can give a result that is too large.

**How it fits:** Call it once for a pipe, then reuse `r` at many flows. For the loss and slope at one flow, use [`hazen_williams_loss`](#hazen_williams_loss) instead.

**Inputs:**
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `c`: Hazen-Williams roughness number, no unit. Finite and more than 0.

**Result:** The resistance `r`, so that the loss is `r` times the flow to a power.

**It fails when:** `length`, `diameter` or `c` is not finite or is not more than 0. It also fails when the result is too large for the number type (this can happen in `f32` for a very small pipe).

**Method:** One formula with the Hazen-Williams constant and the pipe size.

### hazen_williams_loss

**In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

**More detail:** The head loss `h` is the head that friction takes from the water along the pipe. The slope `dh/dq` tells a solver how `h` changes when the flow changes. The method is the [Hazen–Williams equation](https://en.wikipedia.org/wiki/Hazen%E2%80%93Williams_equation). It has no viscosity input, so it suits clean water at ordinary temperatures. The loss has the sign of the flow, so a reversed flow gives a negative `h`.

**How it fits:** It is the Hazen-Williams choice of [`pipe_loss`](#pipe_loss), which a network solve such as [`gga_solve`](#gga_solve) calls. For pipes with a known wall roughness in m, use [`darcy_weisbach_loss`](#darcy_weisbach_loss); for a Manning number, use [`manning_loss`](#manning_loss).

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

**More detail:** The [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number) compares the push of the moving water with the stickiness of the water. Flow below about 2000 is usually smooth (laminar). Flow above about 4000 is usually turbulent. The formula in words is speed times diameter divided by the kinematic viscosity. The speed is the flow divided by the pipe area.

**How it fits:** Call it before [`darcy_friction_factor`](#darcy_friction_factor) to get the number that the friction factor needs. [`darcy_weisbach_loss`](#darcy_weisbach_loss) calls the same formula inside.

**Inputs:**
- `q`: flow in m^3/s. Finite. The sign is ignored.
- `diameter`: inside diameter in m. Finite and more than 0.
- `viscosity`: kinematic viscosity of the water in m^2/s. Finite and more than 0. Do not give dynamic viscosity.

**Result:** The Reynolds number, no unit.

**It fails when:** `q` is not finite. It also fails when `diameter` or `viscosity` is not finite or is not more than 0, or when the result is not finite.

**Method:** Flow speed times diameter, divided by the viscosity.

### darcy_friction_factor

**In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

**More detail:** The friction factor is a number with no unit. It says how strongly the wall pulls on the water. For Re up to 2000 it is `64 / Re`. From Re 4000 it follows the [Swamee–Jain equation](https://en.wikipedia.org/wiki/Swamee%E2%80%93Jain_equation). Between 2000 and 4000 a smooth curve joins the two. A rougher wall (a larger relative roughness) gives a larger factor.

**How it fits:** Get `re` from [`reynolds`](#reynolds), then use the factor in a loss. [`darcy_weisbach_loss`](#darcy_weisbach_loss) does this whole job for you, and it also gives the slope.

**Inputs:**
- `re`: Reynolds number, no unit. Finite and more than 0.
- `rel_roughness`: wall roughness divided by diameter, no unit. Finite and 0 or more. Do not give the roughness in m.

**Result:** The Darcy friction factor, no unit.

**It fails when:** `re` is not finite or is not more than 0. It also fails when `rel_roughness` is not finite or is below 0, or when the result is not finite.

**Method:** A straight formula for smooth flow, the Swamee-Jain formula for turbulent flow, and a smooth blend between them.

### darcy_weisbach_loss

**In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

**More detail:** The [Darcy–Weisbach equation](https://en.wikipedia.org/wiki/Darcy%E2%80%93Weisbach_equation) is the standard physics formula for friction loss in a full pipe. In words, the loss grows with the pipe length and with the square of the speed, and it falls when the pipe gets wider. The friction factor comes from [`darcy_friction_factor`](#darcy_friction_factor). Because it uses the viscosity, it also works for slow flow and for liquids other than cold water. For very slow flow (Re up to 2000) the loss is linear in the flow.

**How it fits:** It is the Darcy-Weisbach choice of [`pipe_loss`](#pipe_loss). For a simple rule with a C number, use [`hazen_williams_loss`](#hazen_williams_loss). [`reynolds`](#reynolds) and [`darcy_friction_factor`](#darcy_friction_factor) show the steps inside.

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

**More detail:** The [Manning formula](https://en.wikipedia.org/wiki/Manning_formula) was first made for open channels. This function uses it for a pipe that is full. The loss grows with the square of the flow and with the square of the Manning number `n`. A rough wall has a large `n`. The slope is exact, so a solver can use it directly.

**How it fits:** It is the Manning choice of [`pipe_loss`](#pipe_loss). Use [`hazen_williams_loss`](#hazen_williams_loss) or [`darcy_weisbach_loss`](#darcy_weisbach_loss) if you have a C number or a wall roughness in m instead.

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

**More detail:** Fittings such as bends, valves and tees make the water swirl and lose head. The loss is `h = k v^2 / (2 g)`, where `v` is the speed, `g` is gravity and `k` is the loss coefficient of the fitting. The coefficient `k` has no unit and comes from you. The loss has the sign of the flow. See also the page on [minor losses](https://en.wikipedia.org/wiki/Minor_losses_in_pipe_flow) for the idea.

**How it fits:** Add it to the pipe loss for the same flow. [`pipe_loss`](#pipe_loss) does this for you when its `minor_loss` field is more than 0.

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `diameter`: inside diameter in m. Finite and more than 0.
- `k`: loss coefficient of the fitting, no unit. Finite and 0 or more. It is not a length.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

**It fails when:** `q` is not finite. It also fails when `diameter` is not finite or is not more than 0, when `k` is not finite or is below 0, or when a result is not finite.

**Method:** The loss is `k` times the velocity head of the flow.

### pipe_loss

**In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

**More detail:** A network solve needs one loss rule for every pipe. This function gives it. You choose a law (Hazen-Williams, Darcy-Weisbach or Manning) and it returns the main loss, plus the loss of the fittings. The result is the pair `[h, dh/dq]` that a Newton-type solver needs ([Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method)).

**How it fits:** Pass it to [`gga_solve`](#gga_solve) or [`eps_run`](#eps_run) as the loss rule. It calls [`hazen_williams_loss`](#hazen_williams_loss), [`darcy_weisbach_loss`](#darcy_weisbach_loss), [`manning_loss`](#manning_loss) and [`minor_loss`](#minor_loss).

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

**More detail:** A pump curve shows the head that a pump adds at each flow. This function makes a typical curve from one design point. The curve is `h = h0 - r q^2`. The head at no flow `h0` is 4/3 of the design head, and the head is 0 at twice the design flow. Use it only when you have no more data.

**How it fits:** Pass the three numbers to [`pump_gain`](#pump_gain). If you have more points from the data sheet, use [`pump_curve_three_points`](#pump_curve_three_points).

**Inputs:**
- `flow`: design flow in m^3/s. Finite and more than 0.
- `head`: design head in m. Finite and more than 0.

**Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2).

**It fails when:** `flow` or `head` is not finite or is not more than 0. It also fails when a result is not finite.

**Method:** The head at no flow is 4/3 of the design head. The head falls to 0 at twice the design flow.

### pump_curve_three_points

**In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

**More detail:** The curve has the form `h = h0 - r q^c`. The first point must be at flow 0, so it gives `h0`. The other two points fix `r` and `c`. The result is exact at the three points. Between them it is a smooth curve that falls as the flow grows.

**How it fits:** Pass the curve to [`pump_gain`](#pump_gain). With only one design point, use [`pump_curve_one_point`](#pump_curve_one_point).

**Inputs:**
- `points`: three pairs `[flow, head]`. Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0).

**Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent.

**It fails when:** A value is not finite, the first flow is not 0, the flows do not rise, or the heads do not fall. It also fails when `r` or `c` is not finite.

**Method:** It solves for the drop factor and the exponent so that the curve goes through the three points.

### pump_gain

**In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

**More detail:** A pump adds head to the water, and this head falls when the flow rises. The function reads the curve at full speed and scales it with the [pump affinity laws](https://en.wikipedia.org/wiki/Affinity_laws). In words, the flow changes with the speed, and the head changes with the square of the speed. The slope is never above 0.

**How it fits:** First make the curve with [`pump_curve_one_point`](#pump_curve_one_point) or [`pump_curve_three_points`](#pump_curve_three_points). The gain then works with the loss functions in a network solve.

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

**More detail:** An emitter is a nozzle, a sprinkler or a leak. The flow is `q = coefficient * p^exponent`, where `p` is the pressure head in m. A pressure of 0 or less gives no flow. The flow has no upper limit, so a very high pressure gives a very high flow.

**How it fits:** If the node should give no more than its demand, use [`pressure_demand`](#pressure_demand) instead.

**Inputs:**
- `coefficient`: flow in m^3/s at 1 m of pressure head. Finite and 0 or more.
- `exponent`: power of the pressure, no unit. Finite and more than 0.
- `pressure`: pressure head in m. Finite. Do not give Pa.

**Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0.

**It fails when:** `coefficient` is not finite or is below 0. It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite.

**Method:** A power law of the pressure head.

### pressure_demand

**In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

**More detail:** In a normal solve the demand is fixed. In real life a node gives less water when the pressure is low. This function models that. Below `p_min` the flow is 0. Above `p_required` it is the full demand. Between the two, the flow is the demand times a power of the share of the pressure range.

**How it fits:** Use it for the demand at a junction in a pressure-driven solve. For a leak with no cap, use [`emitter_flow`](#emitter_flow).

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

**More detail:** The tank is a cylinder (see [cylinder](https://en.wikipedia.org/wiki/Cylinder)), so the floor area is `pi d^2 / 4`. A change of level times this area is a change of volume. The result is in m^2.

**How it fits:** Use it with [`tank_volume`](#tank_volume) and [`tank_step`](#tank_step). Both use the same area.

**Inputs:**
- `tank`: the tank data. Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0.

**Result:** The area in m^2.

**It fails when:** A field of the tank is out of range. It also fails when the area is not finite.

**Method:** Pi times the diameter squared, divided by 4.

### tank_volume

**In plain words:** Tells you how much water a round tank holds at a given level.

**More detail:** The volume is the floor area times the level. The level must lie between the minimum and the maximum level of the tank. The result is in m^3.

**How it fits:** It uses [`tank_area`](#tank_area). To move a tank forward in time, use [`tank_step`](#tank_step).

**Inputs:**
- `tank`: the tank data, as for `tank_area`.
- `level`: water depth above the tank bottom in m. Finite and from `min_level` to `max_level`.

**Result:** The volume in m^3.

**It fails when:** A field of the tank is out of range. It also fails when `level` is not finite or is outside the limits, or when the volume is not finite.

**Method:** The area times the level.

### tank_step

**In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

**More detail:** This is one step of the [Euler method](https://en.wikipedia.org/wiki/Euler_method). The level changes by `inflow * dt / area`. A positive inflow fills the tank, and a negative inflow empties it. Then the level is cut to the minimum and maximum levels of the tank, so the tank never overflows in the model.

**How it fits:** [`eps_run`](#eps_run) calls this rule at each time step. The inflow usually comes from the flows of [`gga_solve`](#gga_solve).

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

**More detail:** A pattern is a list of numbers that repeats. The step is the time for each number. The index is `floor(time / step)`, and it wraps around at the end of the list. The result multiplies the base demand.

**How it fits:** [`eps_run`](#eps_run) uses it to set the demand at each time step. Use the result with [`pressure_demand`](#pressure_demand) or as a plain demand scale.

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

**More detail:** A network obeys two rules. The flows at each junction must add up to the demand, and the loss in each pipe must match the heads at its ends. The global gradient algorithm is a form of [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method): it solves a linear system in each round, and it stops when the change is small. The solve is for one moment in time, so the demands and tank heads stay fixed.

**How it fits:** Use [`work_len`](#work_len) to size the work buffer and [`check_slices`](#check_slices) to check it. The loss rule is usually [`pipe_loss`](#pipe_loss). For a day of changes, use [`eps_run`](#eps_run), which calls this function at each step.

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

**More detail:** EPS means extended-period simulation. At each step the function sets the demands, solves the network, and moves the tanks. It gives the full history in your arrays. It uses a simple forward step ([Euler method](https://en.wikipedia.org/wiki/Euler_method)), so use a short time step when the tanks change fast.

**How it fits:** It calls [`pattern_factor`](#pattern_factor), [`gga_solve`](#gga_solve) and [`tank_step`](#tank_step). Read the network with [`inp_read`](#inp_read) first if it comes from a file.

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

**More detail:** An `.inp` file is the text format of [EPANET](https://en.wikipedia.org/wiki/EPANET). This function reads only the section headers and counts the data lines. It does not check the numbers. The result tells you how big to make the buffers.

**How it fits:** Call it before [`inp_read`](#inp_read). Then size the buffers of the network with the counts.

**Inputs:**
- `text`: the file content as UTF-8 text. It is not a path.

**Result:** The number of junctions, reservoirs, tanks and pipes.

**It fails when:** A section header is bad, or a data line comes before any section. It does not check the numbers.

**Method:** It scans the lines of the core sections and counts the data lines.

### inp_read

**In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

**More detail:** The function fills your buffers with the nodes and pipes of the file. It does not convert the numbers: they stay in the unit of the file. The result names the flow unit and the loss formula of the file. A format error stops the read.

**How it fits:** Call [`inp_counts`](#inp_counts) first to size the buffers. Use [`flow_unit_factor`](#flow_unit_factor) to convert the flows to m^3/s before you call [`gga_solve`](#gga_solve).

**Inputs:**
- `text`: the file content as UTF-8 text.
- `tables`: buffers that you own, with the lengths that `inp_counts` gave. Every number in the file must be finite in the number type.

**Result:** The ids, junctions, reservoirs, tanks and pipes in your buffers, with the flow unit and the loss formula of the file. The numbers are not converted. The default flow unit is gallons per minute.

**It fails when:** A buffer has the wrong length, or the file has a format error. After an error the buffers can hold partial values.

**Method:** It reads the lines of each section in turn and fills the buffers.

### flow_unit_factor

**In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

**More detail:** The file names a flow unit, such as gallons per minute or litres per second. The factor is exact: it comes from the definitions of the units. Multiply a flow from the file by it to get m^3/s. The function cannot fail.

**How it fits:** Use it after [`inp_read`](#inp_read). The solve functions such as [`gga_solve`](#gga_solve) expect SI units.

**Inputs:**
- `units`: the flow unit that `inp_read` returned (for example gallons per minute or litres per second).

**Result:** The factor. Multiply a file flow by it to get m^3/s.

**It fails when:** It never fails.

**Method:** A fixed table of exact unit definitions.

## Buffer sizes

The solve functions use buffers that you own. These two functions help you size and check them.

### work_len

**In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

**More detail:** The work buffer holds the matrix and the other scratch values of the solve. Its length is the junction count squared, plus the junction count, plus two times the pipe count. The library does not allocate memory, so you must give a buffer of at least this length.

**How it fits:** Call it before [`gga_solve`](#gga_solve). [`check_slices`](#check_slices) then checks that your buffers are big enough.

**Inputs:**
- `junctions`: the number of junctions. A count, 0 or more.
- `pipes`: the number of pipes. A count, 0 or more. Keep both counts small enough that the result fits in the integer type.

**Result:** The length of the work buffer, as a count of values.

**It fails when:** It never fails. It does not check the counts.

**Method:** The number of junctions squared, plus the number of junctions, plus two times the number of pipes.

### check_slices

**In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

**More detail:** It compares the lengths of the three buffers with the counts of the network. It checks `work` first, then `heads`, then `flows`. It makes no computation on the values. An early check gives a clear error instead of a failed solve.

**How it fits:** Use [`work_len`](#work_len) to get the size of `work`. Call this check before [`gga_solve`](#gga_solve) or [`eps_run`](#eps_run).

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

**In plain words:** Report the Rust batch implementation. Returns `"scalar"`, or `"avx2"` when the `simd` feature is on and the processor has AVX2.

**More detail:** The batch functions use a vector code path when the processor allows it. This function tells you which path is active.

**How it fits:** It reports the path of [`reynolds_batch`](#reynolds_batch) and [`minor_loss_batch`](#minor_loss_batch).

### force_scalar_kernel

**In plain words:** Force the scalar batch kernel for tests. It exists only with the `simd` feature. Pass `true` to force it and `false` to allow the vector kernel.

**More detail:** This switch makes the batch functions use the plain scalar code. It is for tests that compare the two paths.

**How it fits:** It changes the path of [`reynolds_batch`](#reynolds_batch) and [`minor_loss_batch`](#minor_loss_batch). [`batch_kernel`](#batch_kernel) shows the result.

### reynolds_batch

**In plain words:** Calculate a Reynolds number for each flow, diameter and viscosity in slices. Pass a mutable slice of `Result<T, Error>`. Units and input rules follow `reynolds`.

**More detail:** It applies the formula of [`reynolds`](#reynolds) to a whole slice, so one call replaces a loop. Each output is the same as the scalar result, including the errors.

**How it fits:** Use [`reynolds`](#reynolds) for one value. [`batch_kernel`](#batch_kernel) tells which code path runs.

### minor_loss_batch

**In plain words:** Calculate a minor loss and its flow derivative for each flow, diameter and coefficient in slices. Pass a mutable slice of `Result<[T; 2], Error>`. Units and input rules follow `minor_loss`.

**More detail:** It applies the formula of [`minor_loss`](#minor_loss) to a whole slice, so one call replaces a loop. Each output is the same as the scalar result, including the errors.

**How it fits:** Use [`minor_loss`](#minor_loss) for one value. [`batch_kernel`](#batch_kernel) tells which code path runs.

Both batch functions are in the Rust library only. All slices must have the same length; empty slices are valid. Each output has the exact scalar value or error. A `BatchError::Length` leaves all output entries unchanged.
