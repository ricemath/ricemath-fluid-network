# ricemath-fluid-network

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

## In plain words

This library works out how water moves through a <abbr title="A set of pipes that join at junctions, such as the water pipes of a town.">network of pipes</abbr>. It gives the flow in each pipe and the water pressure at each <abbr title="A point where pipes meet and where water can leave the network.">junction</abbr>.

![A reservoir, a pipe and a junction, with the head of each and the head loss in the pipe](../images/network-heads.svg)

**What you can do with it:**
- Find how much pressure a pipe loses at a given flow: [hazen_williams_loss](#hazen_williams_loss), [darcy_weisbach_loss](#darcy_weisbach_loss) or [manning_loss](#manning_loss). Add bends and valves with [minor_loss](#minor_loss) or [pipe_loss](#pipe_loss).
- Find out if the flow is smooth or turbulent: [reynolds](#reynolds) and [darcy_friction_factor](#darcy_friction_factor).
- Describe a pump from one point or from three measured points: [pump_curve_one_point](#pump_curve_one_point), [pump_curve_three_points](#pump_curve_three_points) and [pump_gain](#pump_gain).
- Model a nozzle, a sprinkler or a leak, and a tap that gets less water when the pressure is low: [emitter_flow](#emitter_flow) and [pressure_demand](#pressure_demand).
- Find the flow in every pipe and the pressure at every junction at one moment: [gga_solve](#gga_solve).
- Run a network through a day, with demands that change and tanks that fill and drain: [eps_run](#eps_run), [tank_step](#tank_step) and [pattern_factor](#pattern_factor).
- Load a network from an [EPANET](https://en.wikipedia.org/wiki/EPANET)-style text file: [inp_counts](#inp_counts), [inp_read](#inp_read) and [flow_unit_factor](#flow_unit_factor).

**Who uses it:**
- Water engineers of a town, who check that the taps at the end of a pipe network still get enough pressure.
- Building services engineers, who size the pipes of a building and its pumps.
- Irrigation designers, who find how much water each emitter gives along a long pipe.
- Teachers and students of [fluid mechanics](https://en.wikipedia.org/wiki/Fluid_mechanics), who want to see each step of a network calculation.
- Software developers, who put these calculations in their own programs. The Rust core is `no_std` and it allocates no memory.

**Main topics:**
- [Water distribution systems](https://en.wikipedia.org/wiki/Water_distribution_system): the pipes, pumps, tanks and reservoirs that bring water to users.
- [Hydraulic head](https://en.wikipedia.org/wiki/Hydraulic_head): the energy of the water, written as a height in m.
- [Friction loss in pipes](https://en.wikipedia.org/wiki/Darcy%E2%80%93Weisbach_equation): three laws for the head that a pipe takes from the flow. They are the [Hazen-Williams equation](https://en.wikipedia.org/wiki/Hazen%E2%80%93Williams_equation), the [Darcy-Weisbach equation](https://en.wikipedia.org/wiki/Darcy%E2%80%93Weisbach_equation) and the [Manning formula](https://en.wikipedia.org/wiki/Manning_formula).
- [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number): a number that tells if the flow is smooth ([laminar](https://en.wikipedia.org/wiki/Laminar_flow)) or [turbulent](https://en.wikipedia.org/wiki/Turbulence).
- [Minor losses](https://en.wikipedia.org/wiki/Minor_losses_in_pipe_flow): the small losses of bends, valves and other fittings.
- [Centrifugal pumps](https://en.wikipedia.org/wiki/Centrifugal_pump) and the [affinity laws](https://en.wikipedia.org/wiki/Affinity_laws): how a pump adds head, and how its speed changes the result.
- [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method): the repeated improvement of a guess that the network solver uses.
- [Euler method](https://en.wikipedia.org/wiki/Euler_method): a simple way to step a value forward in time. The library uses it for tank levels in an <abbr title="A series of steady solves, one for each time step, with changing demand and tank levels.">extended period simulation</abbr>.

**A small example.** A flow of 0.1 m^3/s runs in a pipe that is 1000 m long and 0.3 m wide, with a Hazen-Williams C of 130. The call `hazen_williams_loss(0.1, 1000.0, 0.3, 130.0)` gives a head loss `h` of about 6.43258 m. That is the height of water that the pipe takes from the flow.

## Words to know

- **[Head](https://en.wikipedia.org/wiki/Hydraulic_head):** the energy of the water, written as a height of water in m.
- **[Head loss](https://en.wikipedia.org/wiki/Hydraulic_head):** the head that the water loses by friction in a pipe or a fitting.
- **[Pressure head](https://en.wikipedia.org/wiki/Pressure_head):** the water pressure, written as a height of water in m.
- **[Flow](https://en.wikipedia.org/wiki/Volumetric_flow_rate):** the volume of water that passes a point each second, in m^3/s.
- **<abbr title="A point where pipes meet and where water can leave the network.">Junction</abbr>:** a point where pipes meet and where water can leave the network.
- **<abbr title="A node with a known head that the solver does not change, for example a lake or a big tank.">Fixed-head node</abbr>:** a point with a known head, such as a [lake](https://en.wikipedia.org/wiki/Reservoir) or a big tank.
- **<abbr title="The flow that a user takes from the network at one junction.">Demand</abbr>:** the flow that leaves the network at a junction.
- **[Roughness](https://en.wikipedia.org/wiki/Surface_roughness):** how rough the wall of a pipe is. A rough wall gives more friction.
- **[Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number):** a number with no unit. It tells if the flow is smooth or turbulent.
- **[Turbulent](https://en.wikipedia.org/wiki/Turbulence):** a flow that swirls and mixes. It is not a smooth flow.
- **[Viscosity](https://en.wikipedia.org/wiki/Viscosity):** how thick a liquid is. Honey has a high viscosity. This library uses the [kinematic viscosity](https://en.wikipedia.org/wiki/Viscosity#Kinematic_viscosity) in m^2/s.
- **[Minor loss](https://en.wikipedia.org/wiki/Minor_losses_in_pipe_flow):** the head loss in a bend, a valve or another fitting.
- **<abbr title="A formula that gives the head that a pump adds at each flow.">Pump curve</abbr>:** the head that a pump adds at each flow. See [pump](https://en.wikipedia.org/wiki/Centrifugal_pump).
- **<abbr title="A list of numbers that repeats. Each number scales the demand for one period of time.">Pattern</abbr>:** a list of numbers that repeats and scales the demand over time.
- **[Slope](https://en.wikipedia.org/wiki/Derivative):** how fast a result changes when the input changes. Solvers use it to improve their guess. In this library it is written `dh/dq`.
- **<abbr title="The head that a pump gives at no flow.">Shutoff head</abbr>:** the head of a pump at no flow. The code calls it `h0`.
- **<abbr title="The flow speed in m/s: the flow divided by the area of the pipe cross-section.">Velocity</abbr>:** how fast the water moves in the pipe. The library finds it as the flow divided by the area.
- **[Tank](https://en.wikipedia.org/wiki/Water_tank):** a store of water. The level of a tank rises when more water comes in than leaves.
- **<abbr title="A text file in the EPANET format. It lists the nodes and the pipes of a network in sections such as [JUNCTIONS] and [PIPES].">Network file</abbr>:** a text file with the data of a network, in the style of [EPANET](https://en.wikipedia.org/wiki/EPANET) input files.

## How the parts fit together

![A map of the functions: loss laws feed pipe_loss, pipe_loss and the network data feed gga_solve, and gga_solve feeds eps_run](../images/call-map.svg)

The usual order of calls, from the small parts to the whole run:

1. **One pipe at a time.** Pick a loss law for the water in your pipe.
   - Use [hazen_williams_loss](#hazen_williams_loss) for clean water in pipes with a known C value.
   - Use [darcy_weisbach_loss](#darcy_weisbach_loss) when you know the wall roughness in m and the viscosity. It calls [reynolds](#reynolds) and [darcy_friction_factor](#darcy_friction_factor) inside.
   - Use [manning_loss](#manning_loss) for a Manning n.
   - Use [minor_loss](#minor_loss) for a fitting alone. [pipe_loss](#pipe_loss) joins the law that you choose and the fittings of one pipe, and it is the loss rule that a network solve wants.
2. **Network data.** Fill the network types yourself, or read them from a file with [inp_counts](#inp_counts), then [inp_read](#inp_read). Turn the file flows into m^3/s with [flow_unit_factor](#flow_unit_factor).
3. **Buffers.** [work_len](#work_len) gives the size of the work buffer. [check_slices](#check_slices) finds a size mistake before the solve.
4. **One moment in time.** [gga_solve](#gga_solve) finds the heads and flows.
5. **A run through time.** [eps_run](#eps_run) calls [gga_solve](#gga_solve) at each step. It scales the demands with [pattern_factor](#pattern_factor) and moves each tank with [tank_step](#tank_step). [tank_area](#tank_area) and [tank_volume](#tank_volume) help you check a tank.
6. **Pumps and pressure-driven flows.** [pump_curve_one_point](#pump_curve_one_point) or [pump_curve_three_points](#pump_curve_three_points) builds a pump curve. [pump_gain](#pump_gain) gives the head of the pump at a flow and a speed. [emitter_flow](#emitter_flow) and [pressure_demand](#pressure_demand) give a flow that depends on the pressure.
7. **Many pipes at once (Rust only).** [reynolds_batch](#reynolds_batch) and [minor_loss_batch](#minor_loss_batch) do the work of [reynolds](#reynolds) and [minor_loss](#minor_loss) on slices.

**Measured numbers:** in Rust, the `Measured` type of each `_u` function is the shared type of `ricemath-core`, the same for all ricemath libraries. Read its fields with `value()` and `std_dev()`.

## Pipe losses

A pipe loses head when water flows in it. Each function here gives the loss `h` in m and its slope `dh/dq`. The slope tells how fast the loss grows when the flow grows.

### hazen_williams_resistance

**In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

**More detail:** The [Hazen-Williams equation](https://en.wikipedia.org/wiki/Hazen%E2%80%93Williams_equation) is a rule from experience for water in full pipes. It says that the loss is `h = r |q|^n`, where `n = 1 / 0.54` (about 1.852). The code finds `r = L / B^n` with `B = K C (pi d^2 / 4) (d / 4)^0.63` and `K = 0.849`. The units are SI: `r` is in s^n / m^(3n - 1). A larger `r` means a pipe that resists the flow more. In `f32`, a very small pipe can give an `r` that is too large, and the call fails with `NoValue`.

**How it fits:** Use [hazen_williams_loss](#hazen_williams_loss) when you want the loss at a flow. It does not overflow in `f32`. For other laws see [darcy_weisbach_loss](#darcy_weisbach_loss) and [manning_loss](#manning_loss).

**Inputs:**
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `c`: Hazen-Williams roughness number, no unit. Finite and more than 0.

**Result:** The resistance `r`, so that the loss is `r` times the flow to a power.

**Uncertain form:** `hazen_williams_resistance_u` takes one `Measured` for each input, in the same order. Limits that give a `near_limit` warning: `length`, `diameter` or `c` within 2 standard deviations of 0. Corners (a warning, and the larger +/- is given): none. Jumps (an output is unavailable): none. See [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**It fails when:** `length`, `diameter` or `c` is not finite or is not more than 0. It also fails when the result is too large for the number type (this can happen in `f32` for a very small pipe).

**Method:** One formula with the Hazen-Williams constant and the pipe size.

**Sources:** no source is named. Gap: textbook formula; no source was read.

### hazen_williams_loss

**In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

**More detail:** The [Hazen-Williams equation](https://en.wikipedia.org/wiki/Hazen%E2%80%93Williams_equation) is a rule from experience for water in full pipes. A higher C means a smoother pipe and less loss. The loss grows with the flow to the power `1 / 0.54` (about 1.852). The slope is `dh/dq = n |h| / |q|`, and it is 0 at no flow. The code uses the exact exponents, not the rounded form `10.67 L Q^1.852 / (C^1.852 d^4.87)`, which differs by about 0.1 percent. Example from a test: 0.1 m^3/s in 1000 m of 0.3 m pipe with C = 130 gives `h` = 6.43258 m (to within 1e-5).

**How it fits:** This is the loss of the pipe alone. [pipe_loss](#pipe_loss) adds the fittings. [gga_solve](#gga_solve) needs the slope that this function returns. For the same pipe with a viscosity or a Manning n, use [darcy_weisbach_loss](#darcy_weisbach_loss) or [manning_loss](#manning_loss).

**Inputs:**
- `q`: flow in m^3/s. Finite. A negative value means the water flows the other way.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0. Do not give mm.
- `c`: Hazen-Williams roughness number, no unit. Finite and more than 0.

**Result:** A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope (never below 0).

**Uncertain form:** `hazen_williams_loss_u` takes one `Measured` for each input, in the same order. Limits that give a `near_limit` warning: `length`, `diameter` or `c` within 2 standard deviations of 0. Corners (a warning, and the larger +/- is given): `q` near 0. Jumps (an output is unavailable): the slope output when `q` is within 2 standard deviations of 0; the loss is still given. See [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**It fails when:** `q` is not finite. It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite in the number type.

**Method:** The Hazen-Williams power law of the flow, with its exact slope.

**Sources:** no source is named. Gap: textbook formula; no source was read.

### reynolds

**In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

**More detail:** The [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number) is `Re = v d / viscosity`, where `v = |q| / A` is the flow speed and `A = pi d^2 / 4` is the cross-section of the pipe. Small values (up to about 2000) mean smooth, [laminar](https://en.wikipedia.org/wiki/Laminar_flow) flow. Large values (from about 4000) mean [turbulent](https://en.wikipedia.org/wiki/Turbulence) flow. Between them the flow is in transition. The functions of this library use 2000 and 4000 as these limits. Example from a test: a speed of 1 m/s in a 0.2 m pipe with a viscosity of 1e-6 m^2/s gives 200000.

**How it fits:** Give the result to [darcy_friction_factor](#darcy_friction_factor) as `re`. [darcy_weisbach_loss](#darcy_weisbach_loss) finds the number itself. For many values at once in Rust, use [reynolds_batch](#reynolds_batch).

**Inputs:**
- `q`: flow in m^3/s. Finite. The sign is ignored.
- `diameter`: inside diameter in m. Finite and more than 0.
- `viscosity`: kinematic viscosity of the water in m^2/s. Finite and more than 0. Do not give dynamic viscosity.

**Result:** The Reynolds number, no unit.

**Uncertain form:** `reynolds_u` takes one `Measured` for each input, in the same order. Limits that give a `near_limit` warning: `diameter` or `viscosity` within 2 standard deviations of 0. Corners (a warning, and the larger +/- is given): `q` near 0 (the absolute value). Jumps (an output is unavailable): none. See [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**It fails when:** `q` is not finite. It also fails when `diameter` or `viscosity` is not finite or is not more than 0, or when the result is not finite.

**Method:** Flow speed times diameter, divided by the viscosity.

**Sources:** defined or derived in the method section.

### darcy_friction_factor

**In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

**More detail:** The [Darcy friction factor](https://en.wikipedia.org/wiki/Darcy%E2%80%93Weisbach_equation) `f` has no unit. It sets how much head a pipe loses for a given flow speed. It is the Darcy factor, not the Fanning factor (which is one fourth of it). The code uses three ranges. Up to `Re` = 2000 the flow is laminar and `f = 64 / Re`. From `Re` = 4000 the flow is turbulent and the [Swamee-Jain equation](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae) gives `f = 0.25 / log10(rel_roughness / 3.7 + 5.74 / Re^0.9)^2`. Between 2000 and 4000 a smooth [cubic curve](https://en.wikipedia.org/wiki/Cubic_Hermite_spline) joins the two ranges.

![A log-log curve of the Darcy friction factor against the Reynolds number, with the laminar, blend and turbulent ranges in three colours](../images/friction-factor.svg)

**How it fits:** Find `re` with [reynolds](#reynolds) first. Then use the factor in [darcy_weisbach_loss](#darcy_weisbach_loss), which does both steps for you.

**Inputs:**
- `re`: Reynolds number, no unit. Finite and more than 0.
- `rel_roughness`: wall roughness divided by diameter, no unit. Finite and 0 or more. Do not give the roughness in m.

**Result:** The Darcy friction factor, no unit.

**Uncertain form:** `darcy_friction_factor_u` takes one `Measured` for each input, in the same order. Limits that give a `near_limit` warning: `re` or the relative roughness within 2 standard deviations of the edge of its range. Corners (a warning, and the larger +/- is given): `re` near 2000 and near 4000, where the formula changes. Jumps (an output is unavailable): none. See [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**It fails when:** `re` is not finite or is not more than 0. It also fails when `rel_roughness` is not finite or is below 0, or when the result is not finite.

**Method:** A straight formula for smooth flow, the Swamee-Jain formula for turbulent flow, and a smooth blend between them.

**Sources:** Swamee and Jain (1976) (not read by the authors; the formula is used as published elsewhere). Gap: formula of a paper that nobody here read.

### darcy_weisbach_loss

**In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

**More detail:** The [Darcy-Weisbach equation](https://en.wikipedia.org/wiki/Darcy%E2%80%93Weisbach_equation) comes from the physics of the flow, so it works for any liquid. It says `h = f (length / diameter) v |v| / (2 g)`, with `v = q / A` and `g = 9.80665` m/s^2. Up to `Re` = 2000 the code uses the [Hagen-Poiseuille equation](https://en.wikipedia.org/wiki/Hagen%E2%80%93Poiseuille_equation) `h = 128 viscosity length q / (g pi diameter^4)`. In this range the loss is a straight line of the flow. Above it, `f` comes from `darcy_friction_factor`. The slope `dh/dq` is also given.

**How it fits:** It calls [reynolds](#reynolds) and [darcy_friction_factor](#darcy_friction_factor) inside. It is the alternative to [hazen_williams_loss](#hazen_williams_loss) and [manning_loss](#manning_loss). [pipe_loss](#pipe_loss) adds the fittings.

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `roughness`: wall roughness in m. Finite and 0 or more. Do not give mm or a relative value.
- `viscosity`: kinematic viscosity in m^2/s. Finite and more than 0.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

**Uncertain form:** `darcy_weisbach_loss_u` takes one `Measured` for each input, in the same order. Limits that give a `near_limit` warning: `length`, `diameter`, `viscosity` or `roughness` within 2 standard deviations of the edge of its range. Corners (a warning, and the larger +/- is given): the Reynolds number near 2000 and near 4000. Jumps (an output is unavailable): none. See [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**It fails when:** `q` is not finite. It also fails when `length`, `diameter` or `viscosity` is not finite or is not more than 0, when `roughness` is not finite or is below 0, or when a result is not finite.

**Method:** The Darcy-Weisbach formula with the friction factor of `darcy_friction_factor`.

**Sources:** defined or derived in the method section.

### manning_loss

**In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

**More detail:** The [Manning formula](https://en.wikipedia.org/wiki/Manning_formula) (with the [Chezy formula](https://en.wikipedia.org/wiki/Ch%C3%A9zy_formula)) gives the flow speed as `V = R^(2/3) S^(1/2) / n`. Here `R = d / 4` is the hydraulic radius of a full round pipe and `S` is the slope of the energy line. The code turns this into `h = L n^2 q |q| / (A^2 R^(4/3))`. The slope is `2 L n^2 |q| / (A^2 R^(4/3))`. Both values are 0 at no flow. Example from a test: a 4 m pipe has `R` = 1. With `q = A`, the speed is 1 m/s, and with a length of 2 m and `n` = 1 the loss is 2 m.

**How it fits:** It is the alternative to [hazen_williams_loss](#hazen_williams_loss) and [darcy_weisbach_loss](#darcy_weisbach_loss). Use [pipe_loss](#pipe_loss) with `Law::ChezyManning` to add the fittings.

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `n`: Manning roughness in s/m^(1/3). Finite and more than 0. Do not give a Hazen-Williams C.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

**Uncertain form:** `manning_loss_u` takes one `Measured` for each input, in the same order. Limits that give a `near_limit` warning: `length`, `diameter` or `n` within 2 standard deviations of 0. Corners (a warning, and the larger +/- is given): `q` near 0. Jumps (an output is unavailable): the slope output when `q` is within 2 standard deviations of 0. See [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**It fails when:** `q` is not finite. It also fails when `length`, `diameter` or `n` is not finite or is not more than 0, or when a result is not finite.

**Method:** The Manning formula for a pipe that is full.

**Sources:** defined or derived in the method section.

### minor_loss

**In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

**More detail:** A bend, a valve or a sudden change of size takes head from the flow. The [minor loss](https://en.wikipedia.org/wiki/Minor_losses_in_pipe_flow) is `h = k v |v| / (2 g)`, where `v = q / A` and `v^2 / (2 g)` is the velocity head. The number `k` comes from tables for each type of fitting. The slope is `k |v| / (g A)`. Example from a test: with `q = A` the speed is 1 m/s, and `k = 2 g` (19.6133) gives `h` = 1 m. The word minor does not mean that the loss is small: in a short pipe with many fittings it can be the main loss.

**How it fits:** [pipe_loss](#pipe_loss) adds this loss to the loss of the pipe when the field `minor_loss` of the pipe is more than 0. Call it alone only when the fitting is not part of a pipe. For many values in Rust, use [minor_loss_batch](#minor_loss_batch).

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `diameter`: inside diameter in m. Finite and more than 0.
- `k`: loss coefficient of the fitting, no unit. Finite and 0 or more. It is not a length.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

**Uncertain form:** `minor_loss_u` takes one `Measured` for each input, in the same order. Limits that give a `near_limit` warning: `diameter` or `k` within 2 standard deviations of 0. Corners (a warning, and the larger +/- is given): `q` near 0. Jumps (an output is unavailable): none. See [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**It fails when:** `q` is not finite. It also fails when `diameter` is not finite or is not more than 0, when `k` is not finite or is below 0, or when a result is not finite.

**Method:** The loss is `k` times the velocity head of the flow.

**Sources:** defined or derived in the method section.

### pipe_loss

**Ada:** `Ricemath_Fluid_Network.Loss.Pipe_Loss (Loss_Law, Item, Q)` returns
`Pair_Result`; instantiate the root package with `Float` or `Long_Float`.

**In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

**More detail:** This function gives the total loss of one pipe in one call. The type `Law` picks the main law: `HazenWilliams`, `DarcyWeisbach { viscosity }` or `ChezyManning`. The field `roughness` of the pipe means C, the wall roughness in m, or the Manning n, as the law needs. When the pipe has a `minor_loss` above 0, the loss of the fittings is added to the head and to the slope. The node numbers and the open flag of the pipe are not read.

**How it fits:** Pass it to [gga_solve](#gga_solve) as the loss rule, for example as `|k, q| pipe_loss(law, &pipes[k], q)`. It combines [hazen_williams_loss](#hazen_williams_loss), [darcy_weisbach_loss](#darcy_weisbach_loss), [manning_loss](#manning_loss) and [minor_loss](#minor_loss).

**Inputs:**
- `law`: the law to use: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s, more than 0) or Chezy-Manning.
- `pipe`: the pipe data. `length`, `diameter` and `roughness` are finite and more than 0. `minor_loss` is finite and 0 or more. The roughness is a C value, a wall roughness in m or a Manning n, as `law` says.
- `q`: flow in m^3/s. Finite.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

**Uncertain form:** none. This function takes plain numbers only.

**It fails when:** The viscosity of the law is not finite or is not more than 0. It also fails when the pipe data are out of range, when `q` is not finite, or when a result is not finite.

**Method:** The chosen law gives the main loss. The loss of the fittings is added when `minor_loss` is more than 0.

**Sources:** defined or derived in the method section.

## Pumps

A pump adds head to the water. A pump curve tells how much head the pump adds at each flow.

### pump_curve_one_point

**In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

**More detail:** A pump adds more head when the flow is small. The curve here is a parabola `h = h0 - r q^2` through three points: `(0, 4/3 head)`, the design point `(flow, head)` and `(2 flow, 0)`. So `h0 = 4 head / 3` and `r = head / (3 flow^2)`. The exponent is always 2. Example from a test: 1 m^3/s at 3 m gives `[4, 1, 2]` exactly.

![A pump curve that falls from 4 m at no flow, through the design point of 3 m at 1 m^3/s, to 0 m at 2 m^3/s](../images/pump-curve.svg)

**How it fits:** Give the result to [pump_gain](#pump_gain). If you have measured points, use [pump_curve_three_points](#pump_curve_three_points), which also fits the exponent.

**Inputs:**
- `flow`: design flow in m^3/s. Finite and more than 0.
- `head`: design head in m. Finite and more than 0.

**Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2).

**Uncertain form:** `pump_curve_one_point_u` takes one `Measured` for each input, in the same order. Limits that give a `near_limit` warning: `flow` or `head` within 2 standard deviations of 0. Corners (a warning, and the larger +/- is given): none. Jumps (an output is unavailable): none. See [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**It fails when:** `flow` or `head` is not finite or is not more than 0. It also fails when a result is not finite.

**Method:** The head at no flow is 4/3 of the design head. The head falls to 0 at twice the design flow.

**Sources:** defined or derived in the method section.

### pump_curve_three_points

**In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

**More detail:** The curve `h = h0 - r q^c` goes through the three points. The head at no flow gives `h0`. The exponent is `c = ln(1 + (h1 - h2) / (h0 - h1)) / ln(1 + (q2 - q1) / q1)`, and `r = (h0 - h1) / q1^c`. The code uses `ln_1p` for accuracy when the points lie close together. Example from a test: the points (0, 3), (1, 2) and (2, 1) lie on a straight line and give `[3, 1, 1]`.

**How it fits:** Give the result to [pump_gain](#pump_gain). When you know only the design point, use [pump_curve_one_point](#pump_curve_one_point).

**Inputs:**
- `points`: three pairs `[flow, head]`. Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0).

**Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent.

**Uncertain form:** none. This function takes plain numbers only.

**It fails when:** A value is not finite, the first flow is not 0, the flows do not rise, or the heads do not fall. It also fails when `r` or `c` is not finite.

**Method:** It solves for the drop factor and the exponent so that the curve goes through the three points.

**Sources:** defined or derived in the method section.

### pump_gain

**In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

**More detail:** The [affinity laws](https://en.wikipedia.org/wiki/Affinity_laws) say how speed changes a pump. At the speed ratio `s`, the flow scales with `s` and the head with `s^2`, so `h(q, s) = s^2 h(q / s, 1)`. For the curve `[h0, r, c]` the head gain is `h = s^2 h0 - r s^(2 - c) q^c`. The slope is `-c r s^(2 - c) q^(c - 1)`, which is never above 0. At no flow the gain is `s^2 h0`. The pump does not run backwards: `q` is 0 or more.

**How it fits:** Build the `curve` with [pump_curve_one_point](#pump_curve_one_point) or [pump_curve_three_points](#pump_curve_three_points) first.

**Inputs:**
- `curve`: `[h0, r, c]` from a curve function. All values are finite. `h0` is more than 0, `r` is 0 or more and `c` is more than 0.
- `speed`: speed as a ratio of the full speed (1 is full speed), no unit. Finite and more than 0. Do not give rpm.
- `q`: flow in m^3/s. Finite and 0 or more.

**Result:** A pair `[h, dh/dq]`: the head gain in m and its slope (never above 0).

**Uncertain form:** `pump_gain_u` takes one `Measured` for each input, in the same order (`h0`, `r`, `c`, `speed`, `q`). Limits that give a `near_limit` warning: each input within 2 standard deviations of 0. Corners (a warning, and the larger +/- is given): none. Jumps (an output is unavailable): none. See [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**It fails when:** `curve`, `speed` or `q` is out of range. It also fails when a result is not finite (the slope at no flow when `c` is below 1).

**Method:** The curve at full speed, scaled with the pump affinity laws.

**Sources:** defined or derived in the method section.

## Demand

Demand is the water that leaves the network at a node. These functions find the demand from the pressure head.

### emitter_flow

**In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

**More detail:** An emitter gives a flow that grows with the pressure: `q = C p^gamma`, where `p` is the pressure head. Sprinklers, nozzles and leaks follow such a power law, so this is a simple model of them. The slope is `gamma C p^(gamma - 1)`. At a pressure of 0 or less, the flow and the slope are 0. Example from a test: `C` = 0.001, `gamma` = 0.5 and 25 m give 0.005 m^3/s.

**How it fits:** For a tap that gives its full demand at good pressure, use [pressure_demand](#pressure_demand). You can use the flow as the demand of a junction in the network that you give to [gga_solve](#gga_solve).

**Inputs:**
- `coefficient`: flow in m^3/s at 1 m of pressure head. Finite and 0 or more.
- `exponent`: power of the pressure, no unit. Finite and more than 0.
- `pressure`: pressure head in m. Finite. Do not give Pa.

**Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0.

**Uncertain form:** `emitter_flow_u` takes one `Measured` for each input, in the same order. Limits that give a `near_limit` warning: `coefficient` or `exponent` within 2 standard deviations of the edge of its range. Corners (a warning, and the larger +/- is given): `pressure` near 0. Jumps (an output is unavailable): the slope output near zero pressure; the flow is still given. See [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**It fails when:** `coefficient` is not finite or is below 0. It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite.

**Method:** A power law of the pressure head.

**Sources:** defined or derived in the method section.

### pressure_demand

**In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

**More detail:** This is a model of a demand that depends on the pressure. At or below `p_min` the node gives nothing. At or above `p_required` it gives the full `required` demand. In between, the flow is `required x^exponent`, where `x = (p - p_min) / (p_required - p_min)` is the share of the pressure range. The slope is also given. Example from a test: a demand of 0.01 m^3/s between 0 and 20 m, with exponent 1 and a pressure of 10 m, gives 0.005 m^3/s.

**How it fits:** For a flow that has no upper limit, use [emitter_flow](#emitter_flow). The flow can be the demand of a junction in the network that you give to [gga_solve](#gga_solve).

**Inputs:**
- `required`: full demand in m^3/s. Finite and 0 or more.
- `p_min`: pressure head in m at or below which the flow is 0. Finite.
- `p_required`: pressure head in m at or above which the flow is the full demand. Finite and more than `p_min`.
- `pressure`: the pressure head in m. Finite. It is the fourth argument.
- `exponent`: power for the range between the two limits, no unit. Finite and more than 0.

**Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope.

**Uncertain form:** `pressure_demand_u` takes one `Measured` for each input, in the same order. Limits that give a `near_limit` warning: `required`, `exponent` or the gap between `p_required` and `p_min` within 2 standard deviations of the edge of its range. Corners (a warning, and the larger +/- is given): `pressure` near `p_min` and near `p_required`. Jumps (an output is unavailable): none. See [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**It fails when:** `required` is not finite or is below 0. It also fails when a pressure is not finite, when `p_required` is not more than `p_min`, when `exponent` is not finite or is not more than 0, or when a result is not finite.

**Method:** Between the two limits the flow is the full demand times a power of the share of the pressure range.

**Sources:** Wagner et al. (1988) (not read by the authors; the formula is used as published elsewhere). Gap: formula of a paper that nobody here read.

## Tanks and patterns

A tank stores water. A pattern is a list of numbers that repeats and changes the demand over time.

### tank_area

**In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

**More detail:** The tank is a straight round cylinder, so its floor area is that of a circle: `pi d^2 / 4`. The area does not change with the level. Example from a test: a diameter of 2 m gives an area of pi, about 3.14 m^2.

**How it fits:** [tank_volume](#tank_volume) and [tank_step](#tank_step) use this area.

**Inputs:**
- `tank`: the tank data. Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0.

**Result:** The area in m^2.

**Uncertain form:** none. This function takes plain numbers only.

**It fails when:** A field of the tank is out of range. It also fails when the area is not finite.

**Method:** Pi times the diameter squared, divided by 4.

**Sources:** defined or derived in the method section.

### tank_volume

**In plain words:** Tells you how much water a round tank holds at a given level.

**More detail:** The volume of the water is the area times the depth: `A level`. The level is the depth above the bottom of the tank, not the height above the ground. It must stay between `min_level` and `max_level`. Example from a test: a diameter of 2 m and a level of 2 m give 2 pi, about 6.28 m^3.

**How it fits:** It uses [tank_area](#tank_area). [tank_step](#tank_step) moves the level in time.

**Inputs:**
- `tank`: the tank data, as for `tank_area`.
- `level`: water depth above the tank bottom in m. Finite and from `min_level` to `max_level`.

**Result:** The volume in m^3.

**Uncertain form:** none. This function takes plain numbers only.

**It fails when:** A field of the tank is out of range. It also fails when `level` is not finite or is outside the limits, or when the volume is not finite.

**Method:** The area times the level.

**Sources:** defined or derived in the method section.

### tank_step

**In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

**More detail:** This is one step of the [explicit Euler method](https://en.wikipedia.org/wiki/Euler_method) for the water balance of the tank: the new level is `level + inflow dt / A`. Then the level is cut to the range from `min_level` to `max_level`, so a tank never goes below empty or above full. Use a small `dt`, because the inflow is taken as constant during the step. Example from a test: a diameter of 2 m, a level of 1 m, an inflow of pi m^3/s and `dt` = 1 s give a level of 2 m.

**How it fits:** [eps_run](#eps_run) calls it for every tank at each step, with the net flow of the pipes of the tank. It uses [tank_area](#tank_area).

**Inputs:**
- `tank`: the tank data, as for `tank_area`.
- `level`: the present depth in m. Finite and from `min_level` to `max_level`.
- `inflow`: net flow into the tank in m^3/s. Finite. A negative value means the tank drains.
- `dt`: time step in s. Finite and more than 0.

**Result:** The new level in m. It stays between `min_level` and `max_level`.

**Uncertain form:** none. This function takes plain numbers only.

**It fails when:** A field of the tank is out of range or `level` is out of range. It also fails when `inflow` is not finite, when `dt` is not finite or is not more than 0, or when the level is not finite.

**Method:** The level changes by the inflow times `dt`, divided by the area. Then the level is cut to the limits.

**Sources:** defined or derived in the method section.

### pattern_factor

**In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

**More detail:** A demand pattern is a short list of multipliers that repeats, for example one value for each hour of the day. The step number is `i = floor(time / step)`. The factor is the value at the place `i` modulo the length of the list. Example from a test: the list `[1, 2, 4]` with `step` = 10 s gives 4 at 25 s, and the same 4 at 55 s.

**How it fits:** Multiply the base demand of a junction by this factor. [eps_run](#eps_run) does this at each step before it calls [gga_solve](#gga_solve).

**Inputs:**
- `factors`: the pattern, one or more values with no unit. Each value is finite and 0 or more.
- `step`: the time that one value lasts, in s. Finite and more than 0.
- `time`: the time in s. Finite and 0 or more.

**Result:** The multiplier, no unit.

**Uncertain form:** none. This function takes plain numbers only.

**It fails when:** `factors` is empty or holds a bad value. It also fails when `step` is not finite or is not more than 0, when `time` is not finite or is below 0, or when the result is not finite.

**Method:** It counts how many steps have passed and takes that value of the list. The list starts again at its end.

**Sources:** defined or derived in the method section.

## Network solves

These functions find the flows and heads in a whole network of pipes. You give the buffers. The library does not allocate memory.

### gga_solve

**In plain words:** Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known.

**More detail:** The solver finds the head `H` at each junction and the flow `q` in each pipe so that two rules hold. At each junction, the flow in minus the flow out equals the demand. In each open pipe, the loss `h(q)` equals the head at the start minus the head at the end. The code uses the global gradient algorithm of Todini and Pilati, a form of [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method). Each round it finds the loss and slope of each pipe, then solves a linear system for the new heads with an [LDL^T](https://en.wikipedia.org/wiki/Cholesky_decomposition) factorisation. The first guess is 1 m/s in each open pipe, and a closed pipe carries 0. It stops when the change is at most `tolerance` in two rounds in a row. Number the nodes with the junctions first, then the fixed-head nodes. `Options::standard()` gives a tolerance of `sqrt(eps)` of the type and 100 rounds.

**How it fits:** Make the loss rule with [pipe_loss](#pipe_loss). Size `work` with [work_len](#work_len) and check it with [check_slices](#check_slices). To follow a network through time, use [eps_run](#eps_run).

**Inputs:**
- `net`: the network: junctions (elevation in m, demand in m^3/s), fixed-head nodes (head in m) and pipes. All values are finite and the pipe data are valid.
- `loss`: a function that gives `[h, dh/dq]` for a pipe and a flow, for example one that calls `pipe_loss`.
- `options`: the stop rule. `tolerance` is finite and more than 0. `max_iterations` is 1 or more.
- `work`, `heads`, `flows`: buffers that you own. `work` holds at least `work_len` values. `heads` holds one value for each junction. `flows` holds one value for each pipe.

**Result:** The heads in m and the flows in m^3/s in your buffers, with the number of rounds and the last change.

**Uncertain form:** none. This function takes plain numbers only.

**It fails when:** The network, the options or the buffer sizes are not valid. It also fails when a junction has no path of open pipes to a fixed-head node, when the solve does not settle within `max_iterations`, when a result is not finite, or when `loss` fails.

**Method:** The global gradient method: it guesses the flows and improves them in rounds until the change is small.

**Sources:** Todini and Pilati (1988) (not read by the authors; the formula is used as published elsewhere).

### eps_run

**In plain words:** Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling.

**More detail:** An <abbr title="A series of steady solves, one for each time step, with changing demand and tank levels.">extended period simulation</abbr> is a series of steady solves. At each hydraulic step the demands are scaled with the pattern, and each tank acts as a fixed-head node at its elevation plus its level. The network is solved, and then each tank level moves by the net flow of its pipes. The nodes are numbered in this order: junctions, reservoirs, tanks. The result arrays are `steps` rows of heads and flows. The levels have `steps + 1` rows: the level at the start of each step, then the final level.

**How it fits:** Each step uses [pattern_factor](#pattern_factor), [gga_solve](#gga_solve) (with [pipe_loss](#pipe_loss) as the loss rule) and [tank_step](#tank_step). Size the work buffer with [work_len](#work_len).

**Inputs:**
- `model`: the network, the tanks, the demand pattern and the steps. Times in s, levels and heads in m, flows in m^3/s.
- `hydraulic_step` (in the model): length of one step in s. Finite and more than 0.
- `pattern_step` (in the model): length of one pattern value in s. Finite and more than 0.
- `steps` (in the model): number of steps. 1 or more. The pattern is not empty and has values of 0 or more.
- `options`: as for `gga_solve`.
- Buffers and result arrays that you own, with the sizes that the types `EpsBuffers` and `EpsResults` say.

**Result:** The heads, flows and tank levels for every step, in your arrays.

**Uncertain form:** none. This function takes plain numbers only.

**It fails when:** A tank, the network, the pattern, a step, `steps`, the options or a buffer length is not valid. It also fails when the solve of a step fails, or when a time, demand, tank head or inflow is not finite. After an error the arrays hold partial values.

**Method:** For each step it sets the demands from the pattern, solves the network with `gga_solve`, and moves each tank with the rule of `tank_step`.

**Sources:** defined or derived in the method section.

## Reading a network file

These functions read a network from the text of an EPANET-style input file (an `.inp` file).

### eps_run_curve_euler

**In plain words:** Runs a network through time like [eps_run](#eps_run), but each tank can have a table of level and volume. The level moves with the explicit Euler level step.

**How it fits:** Use [eps_run](#eps_run) for round tanks. A tank with an empty curve is a round tank.

**Inputs:**
- `model`, `options`, buffers and result arrays: as for [eps_run](#eps_run).
- `curves`: one table for each tank, in tank order, of `(level m, volume m^3)` points. A table has at least 2 points, not negative, strictly increasing, and covers the level limits of its tank. An empty table means a round tank.

**Languages:** C, Go, Ada, WebAssembly (JavaScript), Excel, Python and Perl have this function. The Excel function goes over the JavaScript package; its result is a column that spills into the cells below. C# and Java do not have it, because they do not have `eps_run`: it needs a model with nested tables and a scratch buffer of a size that the C library does not give.

**Result:** The heads, flows and tank levels for every step, in your arrays.

**Errors:** `curves` is not valid, or an error of [eps_run](#eps_run).

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** defined or derived in the method section.

### eps_run_curve_trap

**In plain words:** Runs a network through time like [eps_run](#eps_run), but each tank can have a table of level and volume. The level moves with the trapezoidal level step, which solves the network twice in each step.

**How it fits:** Use [eps_run](#eps_run) for round tanks. A tank with an empty curve is a round tank.

**Inputs:**
- `model`, `options`, buffers and result arrays: as for [eps_run](#eps_run).
- `curves`: one table for each tank, in tank order, of `(level m, volume m^3)` points. A table has at least 2 points, not negative, strictly increasing, and covers the level limits of its tank. An empty table means a round tank.

**Languages:** C, Go, Ada, WebAssembly (JavaScript), Excel, Python and Perl have this function. The Excel function goes over the JavaScript package; its result is a column that spills into the cells below. C# and Java do not have it, because they do not have `eps_run`: it needs a model with nested tables and a scratch buffer of a size that the C library does not give.

**Result:** The heads, flows and tank levels for every step, in your arrays.

**Errors:** `curves` is not valid, or an error of [eps_run](#eps_run).

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** defined or derived in the method section.

### inp_counts

**In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

**More detail:** The file is text in the style of an [EPANET](https://en.wikipedia.org/wiki/EPANET) input file. It has sections such as `[JUNCTIONS]`, `[RESERVOIRS]`, `[TANKS]` and `[PIPES]`. The function counts the data lines of these sections and checks only the section headers, not the numbers. The counts tell you how long each buffer must be.

**How it fits:** Call it first. Then give buffers of exactly these lengths to [inp_read](#inp_read).

**Inputs:**
- `text`: the file content as UTF-8 text. It is not a path.

**Result:** The number of junctions, reservoirs, tanks and pipes.

**Uncertain form:** none. This function takes plain numbers only.

**It fails when:** A section header is bad, or a data line comes before any section. It does not check the numbers.

**Method:** It scans the lines of the core sections and counts the data lines.

**Sources:** defined or derived in the method section.

### inp_read

**In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

**More detail:** The function reads the nodes and the options first, then the pipes, because a pipe names its end nodes by their ids. Node numbers run in this order: junctions, reservoirs, tanks. Each number is read as an `f64` and rounded to the number type, and it must be finite. A pipe is open unless its status says `CLOSED`. The options `UNITS` and `HEADLOSS` are read. The flow unit is gallons per minute and the formula is Hazen-Williams when the file does not say otherwise. The numbers are not converted to SI units.

**How it fits:** Get the buffer lengths from [inp_counts](#inp_counts). Turn the flows into m^3/s with [flow_unit_factor](#flow_unit_factor). Then solve the network with [gga_solve](#gga_solve).

**Inputs:**
- `text`: the file content as UTF-8 text.
- `tables`: buffers that you own, with the lengths that `inp_counts` gave. Every number in the file must be finite in the number type.

**Result:** The ids, junctions, reservoirs, tanks and pipes in your buffers, with the flow unit and the loss formula of the file. The numbers are not converted. The default flow unit is gallons per minute.

**Uncertain form:** none. This function takes plain numbers only.

**It fails when:** A buffer has the wrong length, or the file has a format error. After an error the buffers can hold partial values.

**Method:** It reads the lines of each section in turn and fills the buffers.

**Sources:** Rossman (2020) (not read by the authors; the formula is used as published elsewhere). Gap: the format subset is written from memory; EPANET manual not read.

### flow_unit_factor

**In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

**More detail:** A file can give flows in one of ten units: `Cfs`, `Gpm`, `Mgd`, `Imgd`, `Afd`, `Lps`, `Lpm`, `Mld`, `Cmh` or `Cmd`. The factor is the number of m^3/s in one file unit. It comes from exact definitions, for example a litre is 0.001 m^3, so litres per second give 0.001. The [gallon](https://en.wikipedia.org/wiki/Gallon) is the US gallon of 0.003785411784 m^3 (for gallons per minute). Example from a test: 20 litres per second give 0.02 m^3/s.

**How it fits:** Use the unit that [inp_read](#inp_read) returns. It changes flows only, not lengths or diameters.

**Inputs:**
- `units`: the flow unit that `inp_read` returned (for example gallons per minute or litres per second).

**Result:** The factor. Multiply a file flow by it to get m^3/s.

**Uncertain form:** none. This function takes plain numbers only.

**It fails when:** It never fails.

**Method:** A fixed table of exact unit definitions.

**Sources:** defined or derived in the method section.

## More functions

These functions have a line here and the full text on the page of each language.

- `bulk_decay`: Gives the concentration after a first-order decay in the bulk water, in mg/L.
- `wall_rate_first_order`: Gives the first-order wall reaction rate with mass transfer, in 1/s.
- `node_mix`: Gives the flow-weighted concentration at a node.
- `pipe_travel_time`: Gives the time that water needs to pass along a pipe, in s.
- `pipe_step_outlet_lag`: Gives the concentration at a pipe outlet after a step change at the inlet, with the LAG method.
- `tank_cmix_step`: Gives the concentration in a complete-mix tank after one step.
- `tank_fifo_outflow`: Gives the concentration of the water that leaves a FIFO tank.
- `tank_lifo_outflow`: Gives the concentration of the water that leaves a LIFO tank.
- `tank_event_time_lin`: Gives the time in a step at which a round tank reaches a level.
- `curve_tank_event_time_lin`: Gives the time in a step at which a tank with a level-volume curve reaches a level.
- `event_step`: Gives a step that ends at an event.
- `controls_apply_time`: Checks the simple controls and the rules at a time and changes the open state and settings of links.
- `controls_apply_pressure`: Checks the simple controls and the rules against junction heads and changes links.
- `controls_apply_rules`: Checks the rules against heads and time and changes links.
- `inp_pump_read`: Reads one pump of the PUMPS section of a network file.
- `inp_valve_read`: Reads one valve of the VALVES section of a network file.
- `inp_times_read`: Reads the TIMES section of a network file, in seconds.
- `inp_pattern_read`: Reads the multipliers of one pattern of a network file.
- `inp_curve_read`: Reads the points of one curve of a network file.
- `inp_convert_si`: Converts the tables of a network file to SI units.
- `inp_write`: Writes the six core sections of a network as text.

MATLAB has all of these except `inp_write`. The gateway of MATLAB has no way to pass the id tables that `inp_write` needs. The MATLAB page gives this reason.

## Buffer sizes

The solve functions use buffers that you own. These two functions help you size and check them.

### work_len

**In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

**More detail:** The solve builds a square matrix of the junction heads (`junctions` by `junctions` values), a right-hand side (`junctions` values) and two more lists of one value for each pipe. The sum is `junctions^2 + junctions + 2 pipes`. Example: 3 junctions and 5 pipes give 9 + 3 + 10 = 22 values. The library allocates no memory, so you make the buffer.

**How it fits:** Use it before [gga_solve](#gga_solve) or [eps_run](#eps_run). [check_slices](#check_slices) checks the buffer that you made.

**Inputs:**
- `junctions`: the number of junctions. A count, 0 or more.
- `pipes`: the number of pipes. A count, 0 or more. Keep both counts small enough that the result fits in the integer type.

**Result:** The length of the work buffer, as a count of values.

**Uncertain form:** none. This function takes plain numbers only.

**It fails when:** It never fails. It does not check the counts.

**Method:** The number of junctions squared, plus the number of junctions, plus two times the number of pipes.

**Sources:** defined or derived in the method section.

### check_slices

**In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

**More detail:** The solve needs a work buffer and one result slice for the heads and one for the flows. This function compares their lengths with the counts of the network and names the first slice that is wrong, in the order `work`, `heads`, `flows`. A work buffer that is too long is fine. It does not look at the values.

**How it fits:** It uses [work_len](#work_len) for the size of the work buffer. [gga_solve](#gga_solve) runs the same check before it starts.

**Inputs:**
- `net`: the network. Only the counts of junctions and pipes are used.
- `work`: the work buffer. It holds at least `work_len` values. A longer buffer is fine.
- `heads`: one value for each junction. Fixed-head nodes are not counted.
- `flows`: one value for each pipe. Closed pipes are counted.

**Result:** Nothing, when all sizes are right.

**Uncertain form:** none. This function takes plain numbers only.

**It fails when:** `work` is shorter than `work_len`, `heads` does not have one value for each junction, or `flows` does not have one value for each pipe. It checks them in this order.

**Method:** It compares the lengths of the buffers with the counts of the network.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Sources:** defined or derived in the method section.

### batch_kernel

**In plain words:** Report the Rust batch implementation. Returns `"scalar"` without the `simd` feature. With the `simd` feature on, it returns `"avx2"` on an x86-64 processor that has AVX2, `"neon"` on an ARM64 processor, and `"scalar"` on any other processor.

**More detail:** The batch functions can use vector instructions ([SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data)) when the `simd` feature is on and the processor supports them. This function names the code that is in use: `"scalar"`, `"avx2"` or `"neon"`. The result of every kernel is the same as the result of the scalar function.

**How it fits:** It tells which kernel [reynolds_batch](#reynolds_batch) and [minor_loss_batch](#minor_loss_batch) use.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** defined or derived in the method section.

### force_scalar_kernel

**In plain words:** Force the scalar batch kernel for tests. It exists only with the `simd` feature. Pass `true` to force it and `false` to allow the vector kernel.

**More detail:** The function is for tests that compare the scalar code with the vector code. It exists only when the `simd` feature is on. It does not change the results, only which code runs them.

**How it fits:** Call [batch_kernel](#batch_kernel) to see which kernel is active.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** defined or derived in the method section.

### reynolds_batch

**In plain words:** Calculate a Reynolds number for each flow, diameter and viscosity in slices. Pass a mutable slice of `Result<T, Error>`. Units and input rules follow `reynolds`.

**More detail:** Each lane (each position in the slices) is one call of `reynolds`. The output slice holds `Ok(value)` or the error of that lane, so one bad input does not stop the others. All the slices must have the length of `q`, and empty slices are valid. A slice of the wrong length gives `BatchError::Length` and leaves all outputs unchanged. At most 64 lanes use stack storage.

**How it fits:** It does the work of [reynolds](#reynolds) for many pipes. [batch_kernel](#batch_kernel) names the code that runs it.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** same method as `reynolds`.

### minor_loss_batch

**In plain words:** Calculate a minor loss and its flow derivative for each flow, diameter and coefficient in slices. Pass a mutable slice of `Result<[T; 2], Error>`. Units and input rules follow `minor_loss`.

**More detail:** Each lane (each position in the slices) is one call of `minor_loss`. The output holds `Ok([h, dh/dq])` or the error of that lane. The length rules are the same as for `reynolds_batch`: all slices have the length of `q`, and a wrong length gives `BatchError::Length`.

**How it fits:** It does the work of [minor_loss](#minor_loss) for many fittings. [batch_kernel](#batch_kernel) names the code that runs it.

Both batch functions are in the Rust library only. All slices must have the same length; empty slices are valid. Each output has the exact scalar value or error. A `BatchError::Length` leaves all output entries unchanged.

**Uncertain form:** none. This function takes plain numbers only.

**Sources:** same method as `minor_loss`.

## Numbers with an uncertainty

The functions of the demand, head loss and Manning pages (`emitter_flow`, `pressure_demand`, `hazen_williams_resistance`, `hazen_williams_loss`, `manning_loss`) have a second form for a caller who knows the standard deviation of each input. The plain call stays the same. To change a call, pass one `Measured::new(value, std_dev)` for each input, in the same order, to the function with the ending `_u`. The value of the result has the same bits as the plain result.

| Plain call | Uncertain call |
|---|---|
| `manning_loss(q, length, d, n)` | `manning_loss_u(Measured::new(q, sq)?, Measured::new(length, sl)?, Measured::new(d, sd)?, Measured::new(n, sn)?)` |
| `hazen_williams_loss(q, length, d, c)` | `hazen_williams_loss_u(...)`, the same order of inputs |
| `hazen_williams_resistance(length, d, c)` | `hazen_williams_resistance_u(...)` |
| `emitter_flow(coefficient, exponent, pressure)` | `emitter_flow_u(...)` |
| `pressure_demand(required, p_min, p_required, pressure, exponent)` | `pressure_demand_u(...)` |
| `reynolds`, `darcy_friction_factor`, `darcy_weisbach_loss`, `colebrook_friction_factor`, `churchill_friction_factor`, `haaland_friction_factor` | the same name with `_u` |

The ending `_propagate` is the lower form. It takes arrays of values and standard deviations and an optional correlation matrix, and it also gives the partial derivatives of each input.

**Warning near a limit:** When the nominal value plus or minus 2 standard deviations of an input leaves its range, you get the full result with a `near_limit` warning that names the input.

**Corners:** At zero flow the loss functions have a corner (the slope of the slope changes). The result has the `near_limit` warning and a standard deviation that covers both sides.

**Jumps:** Near zero pressure, the slope of `emitter_flow` jumps, so that output is unavailable with a reason; the flow is still given. A function with one output gives an error when that output is unavailable.

In Java the same method name takes one `Measured` for each input and gives an `Uncertain`; see `java/README.md`.

The guide [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) has a worked example, the warnings, the unavailable outputs and the linked inputs.

The full table of limits and seams is in `docs/uncertainty-scope.md`.

## Excel XLL and COBOL

Go, Ada, WebAssembly and Excel have [eps_run_curve_euler](#eps_run_curve_euler) and [eps_run_curve_trap](#eps_run_curve_trap) too. R, Fortran and the Excel XLL have [eps_run_curve_euler](#eps_run_curve_euler) and [eps_run_curve_trap](#eps_run_curve_trap). MATLAB does not expose them: its MEX gateway has no adapter for the nested EPS model, curve, buffer and result slices. The [MATLAB package README](../../matlab/README.md) lists all seven gateway exclusions and their technical reasons.

The Excel XLL has a worksheet function for each function of the C library, with these exceptions. `gga_solve` needs a C callback. `sparse_pcg_solve` needs index arrays and work buffers that a worksheet range does not hold. `error_kind`, `error_kind_name` and `version` give library information and are not calculations. The five water quality functions with an uncertainty form are in the XLL as `_U` functions. The page [docs/excel-xll.md](../excel-xll.md) lists each function and the layout of its ranges.

A COBOL program can call each function of the C library with `CALL`, with these exceptions. `gga_solve` needs a C callback. `eps_run`, `eps_run_curve_euler`, `eps_run_curve_trap`, `inp_convert_si`, `inp_write`, `pipe_loss`, `inp_read` and `check_slices` take C structures by value, which a COBOL `CALL` cannot pass. `sparse_pcg_solve` needs index arrays of C size_t pairs. `error_kind`, `error_kind_name` and `version` give library information. The program `cobol/test/plain_more.cob` calls the other functions that `replay.cob` and the `-U` entries do not cover. The page [cobol/README.md](../../cobol/README.md) has the list.

## Number types

Each function `name` takes `f64`. Its `name_f32` form takes `f32` and rounds the result one time. Its `name_u` form takes measured numbers. Its `name_ratio` form takes integers and exact ratios. A ratio result is exact when the function has an exact ratio formula; otherwise it rounds once to `f64`. A 64-bit integer that `f64` cannot hold exactly is an error. The complete list is in [`docs/number-forms.tsv`](../number-forms.tsv).

For example, `hazen_williams_resistance(1000.0_f64, 0.3, 130.0)` returns about `457.338`; `hazen_williams_resistance_f32(1000.0_f32, 0.3, 130.0)` returns about `457.338_f32`; `hazen_williams_resistance_ratio(1000_i64, (3, 10), 130_i64)` returns about `457.338` after one rounding because this function has no exact ratio formula. An uncertain call is `hazen_williams_resistance_u(Measured::new(1000.0, 1.0)?, Measured::new(0.3, 0.01)?, Measured::new(130.0, 1.0)?)`.

## Measured pipe, tank and event forms

The following Rust forms accept independent measured real fields and return number core uncertainty results. Each retains the plain result bits.

- `law::pipe_loss_u`: see `src/law.rs` for a runnable example and `docs/methods/law.md#pipe_loss_u` for the propagation method.
- `tank::tank_volume_u`: see `src/tank.rs` for a runnable example and `docs/methods/tank.md#tank_volume_u` for the propagation method.
- `tank::tank_step_u`: see `src/tank.rs` for a runnable example and `docs/methods/tank.md#tank_step_u` for the propagation method.

### `tank_fill_time_u`

**In plain words:** Gives the time until a cylindrical tank fills or empties, with a standard deviation for independent measured inputs.

- [`tank_fill_time_u`](#tank_fill_time_u): Time to the cylindrical tank limit with independent input uncertainty; inputs Tank dimensions and level m, net inflow m^3/s, each with a standard deviation; result and standard deviation s. See `src/tank.rs` for a runnable example and [the propagation method](../methods/tank.md#tank_fill_time_u).

### `tank_event_time_lin_u`

**In plain words:** Gives the time until a cylindrical tank reaches a target level, with a standard deviation for independent measured inputs. It gives no event when the target is not reached.

- [`tank_event_time_lin_u`](#tank_event_time_lin_u): Time to a target tank level with independent input uncertainty; inputs Tank dimensions, current and target levels m, net inflow m^3/s, each with a standard deviation; optional result and standard deviation s. See `src/tank_event.rs` for a runnable example and [the propagation method](../methods/tank_event.md#tank_event_time_lin_u).

### `event_step_u`

**In plain words:** Ends a time step at the first event and gives its standard deviation for independent measured inputs.

- [`event_step_u`](#event_step_u): Step ending at the selected event with independent input uncertainty; inputs Requested duration and optional event time s, each with a standard deviation; result and standard deviation s. See `src/tank_event.rs` for a runnable example and [the propagation method](../methods/tank_event.md#event_step_u).
- `tank::tank_area_u`: see `src/tank/uncertain_u.rs` for a runnable example and `docs/methods/tank.md#tank_area_u` for the propagation method.
- `pump::pump_curve_three_points_u`: see `src/pump/uncertain_u.rs` for a runnable example and `docs/methods/pump.md#pump_curve_three_points_u` for the propagation method.
- `quality::node_mix_u`: see `src/quality/uncertain_u.rs` for a runnable example and `docs/methods/quality.md#node_mix_u` for the propagation method.

R exposes `controls_apply_time`, `controls_apply_pressure`, `controls_apply_rules`
and `sparse_pcg_solve`. Each call returns its result in a new list and keeps inputs
unchanged. See [the R package page](../../r/README.md#controls-and-sparse-systems)
for the flat control record and CSR index conventions. In Go the three control
operations are `Controls.ApplyTime`, `Controls.ApplyPressure` and `Controls.ApplyRules`.
