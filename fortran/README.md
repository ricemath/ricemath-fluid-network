# ricemath-fluid-network for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/bl <<cut 1539 chars by kit>>

## What the library does

This library calculates how water moves in a network of pipes. It gives heads, flows, head losses and tank levels. A head is the energy of the water, written as a height in m. The Fortran module is named `ricemath_fluidnetwork`. It calls th <<cut 49 chars by kit>>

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

No call stops your program. Each call gives back a status. The status `RM_FLUIDNETWORK_OK` (0) means success. When a call fails, its output arguments do not change. Pass a detail value as the last argument to learn more. You can leave it ou <<cut 2 chars by kit>>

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

**Result:** A pair `[q, 
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 11341 bytes)
