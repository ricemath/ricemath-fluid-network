# ricemath-fluid-network for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

## What the library does

This library calculates how water moves in a network of pipes. It gives heads, flows, head losses and tank levels. A head is the energy of the water, written as a height in m. The Fortran module is named `ricemath_fluidnetwork`. It calls the C library of this project with `iso_c_binding`.

## Install

You need a Fortran compiler with Fortran 2018 support, the Fortran package manager `fpm` and the C library of this project.

1. Get the C archive for your system from the [releases page](https://github.com/ricemath/ricemath-fluid-network/releases) and extract it. You can also build it from the source with `cargo build --release -p ricemath-fluid-network-capi`.
2. Copy the source of this project next to your own project.
3. Add the package to your `fpm.toml`:

```toml
[dependencies]
ricemath_fluidnetwork = { path = "../ricemath-fluid-network/fortran" }
```

4. Tell `fpm` the folder of the C library:

```sh
fpm run --link-flag "-L$PWD/../ricemath-fluid-network/target/release"
```

If that folder has the shared library, also add the folder to `LD_LIBRARY_PATH`. These commands are for Linux.

## Example

One reservoir at 50 m head feeds one junction that takes 0.05 m^3/s.

<!-- fortran example -->
```fortran
module my_network
  use, intrinsic :: iso_c_binding
  use ricemath_fluidnetwork
  implicit none
  type(RmPipe), target :: pipes(1)
contains
  ! The solve calls this to get the head loss of pipe number index (from 0).
  subroutine loss(index, q, out, ctx) bind(c)
    integer(c_size_t), value :: index
    real(c_double), value :: q
    real(c_double), intent(inout) :: out(2)
    type(c_ptr), value :: ctx
    integer(c_int32_t) :: status
    ! Law 0 is Hazen-Williams. A failed call leaves out unchanged.
    out = 0
    status = rm_fluidnetwork_pipe_loss(RmLaw(0, 0.0_c_double), pipes(index + 1), q, out)
  end subroutine loss
end module my_network

program example
  use my_network
  implicit none
  type(RmJunction), target :: junctions(1)
  type(RmFixedHead), target :: reservoirs(1)
  integer(c_int8_t), target :: scratch(1024)
  real(c_double) :: work(64), heads(1), flows(1)
  type(RmNetwork) :: network
  type(RmStats) :: stats
  integer(c_int32_t) :: status

  junctions(1) = RmJunction(elevation=10, demand=0.05_c_double)
  reservoirs(1) = RmFixedHead(head=50)
  ! Nodes have numbers from 0. The junctions come first, then the reservoirs.
  pipes(1) = RmPipe(start=1, end=0, length=1000, diameter=0.3_c_double, &
                    roughness=130, minor_loss=0, open=1)
  network = RmNetwork(RmSlice_RmJunction_f64(c_loc(junctions), 1), &
                      RmSlice_RmFixedHead_f64(c_loc(reservoirs), 1), &
                      RmSlice_RmPipe_f64(c_loc(pipes), 1), &
                      RmSlice_u8(c_loc(scratch), size(scratch)))
  work = 0
  status = rm_fluidnetwork_gga_solve(network, c_funloc(loss), c_null_ptr, &
      RmOptions(1.0e-8_c_double, 100), work, size(work, kind=c_size_t), &
      heads, 1_c_size_t, flows, 1_c_size_t, stats)
  if (status /= RM_FLUIDNETWORK_OK) error stop 'the solve failed'
  print '(a,f7.3)', 'head (m):', heads(1)
  print '(a,f6.3)', 'flow (m^3/s):', flows(1)
end program example
```

Output:

```text
head (m): 48.218
flow (m^3/s): 0.050
```

## How to read an error

No call stops your program. Each call gives back a status. The status `RM_FLUIDNETWORK_OK` (0) means success. When a call fails, its output arguments do not change. Pass a detail value as the last argument to learn more. You can leave it out.

```fortran
type(RmFluidnetworkErrorDetail) :: detail
real(c_double) :: re
integer(c_int32_t) :: status

status = rm_fluidnetwork_reynolds(0.05_c_double, -1.0_c_double, 1.0e-6_c_double, re, detail)
if (status /= RM_FLUIDNETWORK_OK) then
  print *, rm_string(rm_fluidnetwork_error_kind_name(status))  ! the kind of error
  print *, rm_text_of(detail%field)                            ! the bad input: diameter
  print *, rm_text_of(detail%reason)
end if
```

## Arrays and numbers

- The names on this page are for double precision. For single precision, add `_f32` to the function and type names.
- Nodes have numbers from 0. The junctions come first. Then come the reservoirs, then the tanks.
- A pair result `[h, dh/dq]` is an array of 2 values. A pump curve is an array of 3 values.
- Three pump points are an array `points(2,3)`: flow and head for each point.
- A tank curve is an array `curve(2,n)`: level in m and volume in m^3 for each point.
- A slice type holds the address of your array (`c_loc`) and its length. Your array needs the `target` attribute.
- A pipe has `start`, `end`, `length` (m), `diameter` (m), `roughness`, `minor_loss` and `open` (1 or 0).
- A law has a kind (0 Hazen-Williams, 1 Darcy-Weisbach, 2 Manning) and a viscosity.

## Functions

### hazen_williams_resistance

Fortran call: `status = rm_fluidnetwork_hazen_williams_resistance(length, diameter, c, out, detail)`

**In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

**Inputs:**
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `c`: Hazen-Williams roughness number, no unit. Finite and more than 0.

**Result:** The resistance `r`, so that the loss is `r` times the flow to a power.

### hazen_williams_loss

Fortran call: `status = rm_fluidnetwork_hazen_williams_loss(q, length, diameter, c, out, detail)`

**In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

**Inputs:**
- `q`: flow in m^3/s. Finite. A negative value means the water flows the other way.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0. Do not give mm.
- `c`: Hazen-Williams roughness number, no unit. Finite and more than 0.

**Result:** A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope (never below 0).

### reynolds

Fortran call: `status = rm_fluidnetwork_reynolds(q, diameter, viscosity, out, detail)`

**In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

**Inputs:**
- `q`: flow in m^3/s. Finite. The sign is ignored.
- `diameter`: inside diameter in m. Finite and more than 0.
- `viscosity`: kinematic viscosity of the water in m^2/s. Finite and more than 0. Do not give dynamic viscosity.

**Result:** The Reynolds number, no unit.

### darcy_friction_factor

Fortran call: `status = rm_fluidnetwork_darcy_friction_factor(re, rel_roughness, out, detail)`

**In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

**Inputs:**
- `re`: Reynolds number, no unit. Finite and more than 0.
- `rel_roughness`: wall roughness divided by diameter, no unit. Finite and 0 or more. Do not give the roughness in m.

**Result:** The Darcy friction factor, no unit.

### darcy_weisbach_loss

Fortran call: `status = rm_fluidnetwork_darcy_weisbach_loss(q, length, diameter, roughness, viscosity, out, detail)`

**In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `roughness`: wall roughness in m. Finite and 0 or more. Do not give mm or a relative value.
- `viscosity`: kinematic viscosity in m^2/s. Finite and more than 0.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

### manning_loss

Fortran call: `status = rm_fluidnetwork_manning_loss(q, length, diameter, n, out, detail)`

**In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `n`: Manning roughness in s/m^(1/3). Finite and more than 0. Do not give a Hazen-Williams C.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

### minor_loss

Fortran call: `status = rm_fluidnetwork_minor_loss(q, diameter, k, out, detail)`

**In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `diameter`: inside diameter in m. Finite and more than 0.
- `k`: loss coefficient of the fitting, no unit. Finite and 0 or more. It is not a length.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

### pipe_loss

Fortran call: `status = rm_fluidnetwork_pipe_loss(law, pipe, q, out, detail)`

**In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

**Inputs:**
- `law`: the law to use: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s, more than 0) or Chezy-Manning.
- `pipe`: the pipe data. `length`, `diameter` and `roughness` are finite and more than 0. `minor_loss` is finite and 0 or more. The roughness is a C value, a wall roughness in m or a Manning n, as `law` says.
- `q`: flow in m^3/s. Finite.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

### pump_curve_one_point

Fortran call: `status = rm_fluidnetwork_pump_curve_one_point(flow, head, out, detail)`

**In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

**Inputs:**
- `flow`: design flow in m^3/s. Finite and more than 0.
- `head`: design head in m. Finite and more than 0.

**Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2).

### pump_curve_three_points

Fortran call: `status = rm_fluidnetwork_pump_curve_three_points(points, out, detail)`

**In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

**Inputs:**
- `points`: three pairs `[flow, head]`. Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0).

**Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent.

### pump_gain

Fortran call: `status = rm_fluidnetwork_pump_gain(curve, speed, q, out, detail)`

**In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

**Inputs:**
- `curve`: `[h0, r, c]` from a curve function. All values are finite. `h0` is more than 0, `r` is 0 or more and `c` is more than 0.
- `speed`: speed as a ratio of the full speed (1 is full speed), no unit. Finite and more than 0. Do not give rpm.
- `q`: flow in m^3/s. Finite and 0 or more.

**Result:** A pair `[h, dh/dq]`: the head gain in m and its slope (never above 0).

### emitter_flow

Fortran call: `status = rm_fluidnetwork_emitter_flow(coefficient, exponent, pressure, out, detail)`

**In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

**Inputs:**
- `coefficient`: flow in m^3/s at 1 m of pressure head. Finite and 0 or more.
- `exponent`: power of the pressure, no unit. Finite and more than 0.
- `pressure`: pressure head in m. Finite. Do not give Pa.

**Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0.

### pressure_demand

Fortran call: `status = rm_fluidnetwork_pressure_demand(required, p_min, p_required, pressure, exponent, out, detail)`

**In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

**Inputs:**
- `required`: full demand in m^3/s. Finite and 0 or more.
- `p_min`: pressure head in m at or below which the flow is 0. Finite.
- `p_required`: pressure head in m at or above which the flow is the full demand. Finite and more than `p_min`.
- `pressure`: the pressure head in m. Finite. It is the fourth argument.
- `exponent`: power for the range between the two limits, no unit. Finite and more than 0.

**Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope.

### tank_area

Fortran call: `status = rm_fluidnetwork_tank_area(tank, out, detail)`

**In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

**Inputs:**
- `tank`: the tank data. Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0.

**Result:** The area in m^2.

### tank_volume

Fortran call: `status = rm_fluidnetwork_tank_volume(tank, level, out, detail)`

**In plain words:** Tells you how much water a round tank holds at a given level.

**Inputs:**
- `tank`: the tank data, as for `tank_area`.
- `level`: water depth above the tank bottom in m. Finite and from `min_level` to `max_level`.

**Result:** The volume in m^3.

### tank_step

Fortran call: `status = rm_fluidnetwork_tank_step(tank, level, inflow, dt, out, detail)`

**In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

**Inputs:**
- `tank`: the tank data, as for `tank_area`.
- `level`: the present depth in m. Finite and from `min_level` to `max_level`.
- `inflow`: net flow into the tank in m^3/s. Finite. A negative value means the tank drains.
- `dt`: time step in s. Finite and more than 0.

**Result:** The new level in m. It stays between `min_level` and `max_level`.

### pattern_factor

Fortran call: `status = rm_fluidnetwork_pattern_factor(factors, factors_len, step, time, out, detail)`

**In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

**Inputs:**
- `factors`: the pattern, one or more values with no unit. Each value is finite and 0 or more.
- `step`: the time that one value lasts, in s. Finite and more than 0.
- `time`: the time in s. Finite and 0 or more.

**Result:** The multiplier, no unit.

### gga_solve

Fortran call: `status = rm_fluidnetwork_gga_solve(net, loss, ctx, options, work, work_len, heads, heads_len, flows, flows_len, out, detail)`

**In plain words:** Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known.

**Inputs:**
- `net`: the network: junctions (elevation in m, demand in m^3/s), fixed-head nodes (head in m) and pipes. All values are finite and the pipe data are valid.
- `loss`: a function that gives `[h, dh/dq]` for a pipe and a flow, for example one that calls `pipe_loss`.
- `options`: the stop rule. `tolerance` is finite and more than 0. `max_iterations` is 1 or more.
- `work`, `heads`, `flows`: buffers that you own. `work` holds at least `work_len` values. `heads` holds one value for each junction. `flows` holds one value for each pipe.

**Result:** The heads in m and the flows in m^3/s in your buffers, with the number of rounds and the last change.

### eps_run

Fortran call: `status = rm_fluidnetwork_eps_run(model, options, buffers, results, detail)`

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

Fortran call: `status = rm_fluidnetwork_eps_run_curve_euler(model, curves, options, buffers, results, detail)`

**In plain words:** Runs a network through time like `eps_run`, but each tank can have a table of level and volume. The level moves with the explicit Euler level step.

**Inputs:**
- `curves`: `counts` holds one point count for each tank (0 gives a round tank). `values` holds all level (m) and volume (m^3) pairs in tank order.
- The other arguments: as for `eps_run`. For the trapezoidal run, `work` also holds `nj + np` values.

**Result:** The heads, flows and tank levels for every step, in your arrays. `status` is not 0 for a curve that does not cover the tank limits.

### eps_run_curve_trap

Fortran call: `status = rm_fluidnetwork_eps_run_curve_trap(model, curves, options, buffers, results, detail)`

**In plain words:** Runs a network through time like `eps_run`, but each tank can have a table of level and volume. The level moves with the trapezoidal level step.

**Inputs:**
- `curves`: `counts` holds one point count for each tank (0 gives a round tank). `values` holds all level (m) and volume (m^3) pairs in tank order.
- The other arguments: as for `eps_run`. For the trapezoidal run, `work` also holds `nj + np` values.

**Result:** The heads, flows and tank levels for every step, in your arrays. `status` is not 0 for a curve that does not cover the tank limits.

### inp_counts

Fortran call: `status = rm_fluidnetwork_inp_counts(text, text_len, out, detail)`

**In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

**Inputs:**
- `text`: the file content as UTF-8 text. It is not a path.

**Result:** The number of junctions, reservoirs, tanks and pipes.

### inp_read

Fortran call: `status = rm_fluidnetwork_inp_read(text, text_len, tables, out, detail)`

**In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

**Inputs:**
- `text`: the file content as UTF-8 text.
- `tables`: buffers that you own, with the lengths that `inp_counts` gave. Every number in the file must be finite in the number type.

**Result:** The ids, junctions, reservoirs, tanks and pipes in your buffers, with the flow unit and the loss formula of the file. The numbers are not converted. The default flow unit is gallons per minute.

### flow_unit_factor

Fortran call: `status = rm_fluidnetwork_flow_unit_factor(units, out, detail)`

**In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

**Inputs:**
- `units`: the flow unit that `inp_read` returned (for example gallons per minute or litres per second).

**Result:** The factor. Multiply a file flow by it to get m^3/s.

### work_len

Fortran call: `status = rm_fluidnetwork_work_len(junctions, pipes, out, detail)`

**In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

**Inputs:**
- `junctions`: the number of junctions. A count, 0 or more.
- `pipes`: the number of pipes. A count, 0 or more. Keep both counts small enough that the result fits in the integer type.

**Result:** The length of the work buffer, as a count of values.

### check_slices

Fortran call: `status = rm_fluidnetwork_check_slices(net, work, work_len, heads, heads_len, flows, flows_len, detail)`

**In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

**Inputs:**
- `net`: the network. Only the counts of junctions and pipes are used.
- `work`: the work buffer. It holds at least `work_len` values. A longer buffer is fine.
- `heads`: one value for each junction. Fixed-head nodes are not counted.
- `flows`: one value for each pipe. Closed pipes are counted.

**Result:** Nothing, when all sizes are right.

### Other calls

Each call is named `rm_fluidnetwork_` and then the name below. It gives a status and puts the result in an output argument.

- `colebrook_friction_factor(re, rel_roughness)`. Inputs: `re` (Reynolds number, no unit), `rel_roughness` (roughness divided by diameter, no unit). Result: the Colebrook friction factor and its slope `df/dRe`.
- `churchill_friction_factor(re, rel_roughness)`. Inputs: `re`, `rel_roughness` (no unit). Result: the Churchill friction factor, no unit.
- `haaland_friction_factor(re, rel_roughness)`. Inputs: `re`, `rel_roughness` (no unit). Result: the Haaland friction factor, no unit.
- `version()`. No inputs. Result: the version of the C library.
- `pump_flow_at_head(curve, speed, head)`. Inputs: `curve` (`[h0, r, c]` of a pump curve), `speed` (relative speed, no unit), `head` (m). Result: the flow in m^3/s and its slope.
- `tank_fill_time(tank, level, inflow)`. Inputs: `tank`, `level` (m), `inflow` (m^3/s, negative when the tank drains). Result: the time in s until the tank is full or empty.
- `curve_tank_volume(curve, level)`. Inputs: `curve` (table of `level` in m and `volume` in m^3), `level` (m). Result: the volume in m^3.
- `curve_tank_level(curve, volume)`. Inputs: `curve`, `volume` (m^3). Result: the level in m.
- `curve_tank_fill_time(curve, level, inflow)`. Inputs: `curve`, `level` (m), `inflow` (m^3/s). Result: the time in s until the tank is full or empty.
- `curve_tank_step(curve, level, inflow, dt)`. Inputs: `curve`, `level` (m), `inflow` (m^3/s), `dt` (s). Result: the new level in m.
- `ldlt_solve(a, b)`. Inputs: `a` (a symmetric matrix), `b` (the right side). Result: the solution `x` of `a x = b`.

Not in this language: batch_kernel, minor_loss_batch, reynolds_batch, force_scalar_kernel

## Uncertainty of the results

Plain calls do not change. Every call that you write as shown above keeps its arguments, its result and its error behaviour. The measured calls on this page are an addition for the functions that take real numbers: `reynolds`, `darcy_friction_factor`, `colebrook_friction_factor`, `churchill_friction_factor`, `haaland_friction_factor`, `darcy_weisbach_loss`, `darcy_weisbach_loss_cw`, `emitter_flow`, `pressure_demand`, `hazen_williams_resistance`, `hazen_williams_loss`, `hazen_williams_loss_rhw`, `manning_loss`, `minor_loss`, `pump_curve_one_point`, `bulk_decay`, `wall_rate_first_order`, `pipe_travel_time`, `pipe_step_outlet_lag` and `tank_cmix_step`.

A measured call has the same name and the same argument order. Give each real input as `RmMeasured(value, std_dev)`, where `std_dev` is the standard deviation of the input (0 for an exact input). Give an `RmMeasuredOut` for each output. It holds `value`, `std_dev` and `note`.

```fortran
type(RmMeasuredOut) :: re_measured
real(c_double) :: re, grad(1, 3)
integer(c_int32_t) :: status

! Plain call: a number comes back.
status = rm_fluidnetwork_reynolds(0.05_c_double, 0.3_c_double, 1.0e-6_c_double, re)

! Measured call: same name, same order. The result has a value, a standard deviation and a note.
status = rm_fluidnetwork_reynolds(RmMeasured(0.05_c_double, 0.002_c_double), &
                                  RmMeasured(0.3_c_double, 0.01_c_double), &
                                  RmMeasured(1.0e-6_c_double, 0.0_c_double), re_measured, grad=grad)
print *, re_measured%value, re_measured%std_dev
```

The value of a measured call has the same bits as the plain call. After `detail` you can add two optional arguments by name:

- `corr`: the correlation matrix of the inputs, `corr(n, n)`. Leave it out for independent inputs (the identity matrix).
- `grad`: gets the gradient, `grad(output, input)`: the derivative of each output with respect to each input.

A wrong size of `corr` or `grad` is an `RM_FLUIDNETWORK_INVALID_INPUT` status. A `std_dev` that is negative, infinite or NaN is an error, and so is an input outside its range. For single precision, add `_f32` to the function and the type names (`RmMeasured_f32`, `RmMeasuredOut_f32`).

### How to read the note

A call that gives back status 0 can still carry a note on an output. Read the note after every measured call:

- `rm_note_kind(note)` is `RM_FLUID_NETWORK_NOTE_NONE` (0), `RM_FLUID_NETWORK_NOTE_NEAR_LIMIT` (1) or `RM_FLUID_NETWORK_NOTE_UNAVAILABLE` (2).
- `rm_note_input(note)` is the position of the input that the note names, counted from 1 in the argument order (0 for none).
- `rm_note_text(note, names)` is the text. Give the names of the inputs (for example `rm_fluidnetwork_reynolds_inputs`) to add the input name, such as `near_limit: diameter`.

`near_limit` means that an input is within two standard deviations of the end of its range, or that a nearby switch point of the formula can change the result. The value is still given. `unavailable` means that this output cannot be given: its `value` and `std_dev` are NaN, and the other outputs stay normal. When no output can be given, the call returns an error.

The guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md) has a worked example, warnings, unavailable outputs and linked inputs.

## Release notes

The newest entry is first. Only changes that a Fortran user can see are listed.

- **Unreleased:** Calls with measured inputs, with the same names as the plain calls, are added (see "Uncertainty of the results"). Plain calls do not change.
- **Unreleased:** The first Fortran package is in the `fortran/` folder. Install it from the source.

## Source

The [source folder](https://github.com/ricemath/ricemath-fluid-network/tree/main/fortran) holds the package.

The measured tank fill and event forms are available in Rust. Their bindings come with a separate language task.
Not in this language: tank_fill_time_u, tank_event_time_lin_u, event_step_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
