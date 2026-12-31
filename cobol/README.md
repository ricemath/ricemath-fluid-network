# ricemath-fluid-network for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

## What the library does

This library calculates how water moves in a network of pipes. It gives heads, flows, head losses and tank levels. A head is the energy of the water, written as a height in m. The COBOL files call the C library of this project with `CALL`.

## Install

You need GnuCOBOL (`cobc`) and the C library of this project. Build the C archive with `cargo build --release -p ricemath-fluid-network-capi`. The folder `cobol/copybooks` holds the copybooks:

- `RMCONST.cpy` has the status codes and the law codes.
- `RMTYPES.cpy` has the data layouts of the C structures.

Compile your program with the archive, and call the library with static calls:

```sh
cobc -x -fstatic-call -I cobol/copybooks my_program.cob \
  target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm
```

## Example

Pass numbers by value (`COMP-2` is a C double) and the result by reference. The last argument is the error detail from `RMTYPES.cpy`. Each call gives back a status; 0 means success.

```cobol
       WORKING-STORAGE SECTION.
       COPY RMCONST.
       COPY RMTYPES.
       01 RE-OUT   COMP-2.
       01 WS-RC    BINARY-LONG.
       PROCEDURE DIVISION.
           CALL "rm_fluidnetwork_reynolds" USING
               BY VALUE 0.05 BY VALUE 0.3 BY VALUE 0.000001
               BY REFERENCE RE-OUT BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

## How to read an error

No call stops your program. When a call fails, its output arguments do not change. The low byte of the status is the kind of error (see `RMCONST.cpy`). `RM-DETAIL-FIELD` names the bad input and `RM-DETAIL-REASON` gives the reason.

## Uncertainty of the results

You can pass a standard deviation with each input. The copybooks `RMUNCD.cpy`, `RMUNCL.cpy` and `RMUNCP.cpy` give one entry ending in `-U` for each function that has this form. Copy `RMUNCD` and `RMUNCL` in the data division, and `RMUNCP` at the end of the procedure division.

For a function such as `reynolds`, `RM-REYNOLDS-UD` holds the arrays: `VALUE`, `STD-DEV`, `CORR`, `OUT-VALUE`, `OUT-STD-DEV`, `OUT-NOTE` and `GRAD`. Fill `VALUE` and `STD-DEV` in the order of the plain call. Then `PERFORM RM-REYNOLDS-U`. The paragraph calls `rm_fluidnetwork_reynolds_propagate` with the arrays by reference and puts the status in `RM-U-STATUS`.

- With `USE-CORR` set to 0 the inputs are independent. With `USE-CORR` set to 1 you give the correlation matrix in `CORR`, row by row.
- A standard deviation of 0 marks an exact input. A negative, infinite or NaN standard deviation is an error that names `std_dev`.
- `GRAD` holds the gradient, one row for each output and one column for each input.
- Read `OUT-NOTE` after every call. A note of 0 means nothing to report. The low byte is the kind: 1 is `near_limit` (an interval of two standard deviations of an input leaves its range, the result is still complete) and 2 is `unavailable` (the output is NaN). The rest is the position of the named input, from 1.
- `MOVE` the note to `RM-U-NOTE` and `PERFORM RM-NOTE-TEXT-U`. The text is in `RM-U-TEXT`, the kind in `RM-U-NOTE-KIND` and the input in `RM-U-NOTE-INPUT`.
- A call where no output can be used gives an error status.

Side by side, the plain call and the call with uncertainty:

```cobol
      * Plain call
           CALL "rm_fluidnetwork_reynolds" USING
               BY VALUE Q BY VALUE DIA BY VALUE NU
               BY REFERENCE RE-OUT BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
      * Call with uncertainty
           MOVE Q   TO RM-REYNOLDS-UD-VALUE(1)
           MOVE 0.002 TO RM-REYNOLDS-UD-STD-DEV(1)
           MOVE DIA TO RM-REYNOLDS-UD-VALUE(2)
           MOVE 0   TO RM-REYNOLDS-UD-STD-DEV(2)
           MOVE NU  TO RM-REYNOLDS-UD-VALUE(3)
           MOVE 0   TO RM-REYNOLDS-UD-STD-DEV(3)
           MOVE 0   TO RM-REYNOLDS-UD-USE-CORR
           PERFORM RM-REYNOLDS-U
           MOVE RM-REYNOLDS-UD-OUT-NOTE(1) TO RM-U-NOTE
           PERFORM RM-NOTE-TEXT-U
```

Plain calls do not change. The program `cobol/test/uncertain.cob` shows the note handling and checks every part of this section.

The guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md) has a worked example, warnings, unavailable outputs and linked inputs.

## Functions

This page has a section for each function that the COBOL package has, in the order of the [function reference](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/functions.md). Each call is a C function of the C library. Each one returns a status in `WS-RC`; 0 means success.

Data items that the calls on this page use:

```cobol
       01 WS-RC     BINARY-LONG.
       01 WS-OUT    COMP-2.
       01 WS-OUT2.
          05 WS-OUT2-V COMP-2 OCCURS 2.
       01 WS-OUT3.
          05 WS-OUT3-V COMP-2 OCCURS 3.
       01 WS-COUNT  BINARY-DOUBLE UNSIGNED.
```

Pass `COMP-2` numbers by value. Pass the result items and `RM-DETAIL` by reference. A pair result such as `[h, dh/dq]` is in `WS-OUT2-V(1)` and `WS-OUT2-V(2)`.

The entries ending in `-U` exist for: `reynolds`, `darcy_friction_factor`, `colebrook_friction_factor`, `churchill_friction_factor`, `haaland_friction_factor`, `darcy_weisbach_loss`, `emitter_flow`, `pressure_demand`, `hazen_williams_resistance`, `hazen_williams_loss`, `manning_loss`, `minor_loss`, `pump_curve_one_point`, `pump_gain`, `pump_flow_at_head`, `bulk_decay`, `wall_rate_first_order`, `pipe_travel_time`, `pipe_step_outlet_lag`, `tank_cmix_step`, `hazen_williams_loss_rhw` and `darcy_weisbach_loss_cw`. The paragraph name is `RM-` plus the function name in capitals with hyphens, plus `-U`.

### hazen_williams_resistance

**In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_hazen_williams_resistance(double length, double diameter, double c, double *out, RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_hazen_williams_resistance" USING
               BY VALUE LENGTH
               BY VALUE DIAMETER
               BY VALUE C
               BY REFERENCE WS-OUT
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `c`: Hazen-Williams roughness number, no unit. Finite and more than 0.

**Result:** The resistance `r`, so that the loss is `r` times the flow to a power.

**It fails when:** `length`, `diameter` or `c` is not finite or is not more than 0. It also fails when the result is too large for the number type (this can happen in `f32` for a very small pipe).

### hazen_williams_loss

**In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_hazen_williams_loss(double q, double length, double diameter, double c, double (*out)[2], RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_hazen_williams_loss" USING
               BY VALUE Q
               BY VALUE LENGTH
               BY VALUE DIAMETER
               BY VALUE C
               BY REFERENCE WS-OUT2
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `q`: flow in m^3/s. Finite. A negative value means the water flows the other way.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0. Do not give mm.
- `c`: Hazen-Williams roughness number, no unit. Finite and more than 0.

**Result:** A pair `[h, dh/dq]`: the head loss in m (it has the sign of the flow) and its slope (never below 0).

**It fails when:** `q` is not finite. It also fails when `length`, `diameter` or `c` is not finite or is not more than 0, or when a result is not finite in the number type.

### reynolds

**In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_reynolds(double q, double diameter, double viscosity, double *out, RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_reynolds" USING
               BY VALUE Q
               BY VALUE DIAMETER
               BY VALUE VISCOSITY
               BY REFERENCE WS-OUT
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `q`: flow in m^3/s. Finite. The sign is ignored.
- `diameter`: inside diameter in m. Finite and more than 0.
- `viscosity`: kinematic viscosity of the water in m^2/s. Finite and more than 0. Do not give dynamic viscosity.

**Result:** The Reynolds number, no unit.

**It fails when:** `q` is not finite. It also fails when `diameter` or `viscosity` is not finite or is not more than 0, or when the result is not finite.

### darcy_friction_factor

**In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_darcy_friction_factor(double re, double rel_roughness, double *out, RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_darcy_friction_factor" USING
               BY VALUE RE
               BY VALUE REL-ROUGHNESS
               BY REFERENCE WS-OUT
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `re`: Reynolds number, no unit. Finite and more than 0.
- `rel_roughness`: wall roughness divided by diameter, no unit. Finite and 0 or more. Do not give the roughness in m.

**Result:** The Darcy friction factor, no unit.

**It fails when:** `re` is not finite or is not more than 0. It also fails when `rel_roughness` is not finite or is below 0, or when the result is not finite.

### darcy_weisbach_loss

**In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_darcy_weisbach_loss(double q, double length, double diameter, double roughness, double viscosity, double (*out)[2], RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_darcy_weisbach_loss" USING
               BY VALUE Q
               BY VALUE LENGTH
               BY VALUE DIAMETER
               BY VALUE ROUGHNESS
               BY VALUE VISCOSITY
               BY REFERENCE WS-OUT2
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `roughness`: wall roughness in m. Finite and 0 or more. Do not give mm or a relative value.
- `viscosity`: kinematic viscosity in m^2/s. Finite and more than 0.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

**It fails when:** `q` is not finite. It also fails when `length`, `diameter` or `viscosity` is not finite or is not more than 0, when `roughness` is not finite or is below 0, or when a result is not finite.

### manning_loss

**In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_manning_loss(double q, double length, double diameter, double n, double (*out)[2], RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_manning_loss" USING
               BY VALUE Q
               BY VALUE LENGTH
               BY VALUE DIAMETER
               BY VALUE N
               BY REFERENCE WS-OUT2
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `length`: pipe length in m. Finite and more than 0.
- `diameter`: inside diameter in m. Finite and more than 0.
- `n`: Manning roughness in s/m^(1/3). Finite and more than 0. Do not give a Hazen-Williams C.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

**It fails when:** `q` is not finite. It also fails when `length`, `diameter` or `n` is not finite or is not more than 0, or when a result is not finite.

### minor_loss

**In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_minor_loss(double q, double diameter, double k, double (*out)[2], RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_minor_loss" USING
               BY VALUE Q
               BY VALUE DIAMETER
               BY VALUE K
               BY REFERENCE WS-OUT2
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `q`: flow in m^3/s. Finite.
- `diameter`: inside diameter in m. Finite and more than 0.
- `k`: loss coefficient of the fitting, no unit. Finite and 0 or more. It is not a length.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

**It fails when:** `q` is not finite. It also fails when `diameter` is not finite or is not more than 0, when `k` is not finite or is below 0, or when a result is not finite.

### pipe_loss

**In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_pipe_loss(RmLaw law, const RmPipe *pipe, double q, double (*out)[2], RmFluidnetworkErrorDetail *detail);
```

This function takes at least one struct by value. COBOL has no by-value group item, so the test program of this package does not call it. Call it from a small C wrapper that you link in, or use the plain functions of this page. `RMTYPES.cpy` has the layouts of the structs that exist there.

**Inputs:**
- `law`: the law to use: Hazen-Williams, Darcy-Weisbach (with a viscosity in m^2/s, more than 0) or Chezy-Manning.
- `pipe`: the pipe data. `length`, `diameter` and `roughness` are finite and more than 0. `minor_loss` is finite and 0 or more. The roughness is a C value, a wall roughness in m or a Manning n, as `law` says.
- `q`: flow in m^3/s. Finite.

**Result:** A pair `[h, dh/dq]`: the head loss in m and its slope.

**It fails when:** The viscosity of the law is not finite or is not more than 0. It also fails when the pipe data are out of range, when `q` is not finite, or when a result is not finite.

### pump_curve_one_point

**In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_pump_curve_one_point(double flow, double head, double (*out)[3], RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_pump_curve_one_point" USING
               BY VALUE FLOW
               BY VALUE HEAD
               BY REFERENCE WS-OUT3
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `flow`: design flow in m^3/s. Finite and more than 0.
- `head`: design head in m. Finite and more than 0.

**Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent (always 2).

**It fails when:** `flow` or `head` is not finite or is not more than 0. It also fails when a result is not finite.

### pump_curve_three_points

**In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_pump_curve_three_points(const double (*points)[3][2], double (*out)[3], RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_pump_curve_three_points" USING
               BY REFERENCE POINTS
               BY REFERENCE WS-OUT3
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `points`: three pairs `[flow, head]`. Flow in m^3/s and head in m. All values are finite. The first flow is 0. The flows rise (0 < q1 < q2). The heads fall (h0 > h1 > h2 >= 0).

**Result:** The curve `[h0, r, c]`: the head at no flow in m, a drop factor and an exponent.

**It fails when:** A value is not finite, the first flow is not 0, the flows do not rise, or the heads do not fall. It also fails when `r` or `c` is not finite.

### pump_gain

**In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_pump_gain(const double (*curve)[3], double speed, double q, double (*out)[2], RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_pump_gain" USING
               BY REFERENCE CURVE
               BY VALUE SPEED
               BY VALUE Q
               BY REFERENCE WS-OUT2
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `curve`: `[h0, r, c]` from a curve function. All values are finite. `h0` is more than 0, `r` is 0 or more and `c` is more than 0.
- `speed`: speed as a ratio of the full speed (1 is full speed), no unit. Finite and more than 0. Do not give rpm.
- `q`: flow in m^3/s. Finite and 0 or more.

**Result:** A pair `[h, dh/dq]`: the head gain in m and its slope (never above 0).

**It fails when:** `curve`, `speed` or `q` is out of range. It also fails when a result is not finite (the slope at no flow when `c` is below 1).

### emitter_flow

**In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_emitter_flow(double coefficient, double exponent, double pressure, double (*out)[2], RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_emitter_flow" USING
               BY VALUE COEFFICIENT
               BY VALUE EXPONENT
               BY VALUE PRESSURE
               BY REFERENCE WS-OUT2
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `coefficient`: flow in m^3/s at 1 m of pressure head. Finite and 0 or more.
- `exponent`: power of the pressure, no unit. Finite and more than 0.
- `pressure`: pressure head in m. Finite. Do not give Pa.

**Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope. A pressure of 0 or less gives 0 and 0.

**It fails when:** `coefficient` is not finite or is below 0. It also fails when `exponent` is not finite or is not more than 0, when `pressure` is not finite, or when a result is not finite.

### pressure_demand

**In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_pressure_demand(double required, double p_min, double p_required, double pressure, double exponent, double (*out)[2], RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_pressure_demand" USING
               BY VALUE REQUIRED
               BY VALUE P-MIN
               BY VALUE P-REQUIRED
               BY VALUE PRESSURE
               BY VALUE EXPONENT
               BY REFERENCE WS-OUT2
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `required`: full demand in m^3/s. Finite and 0 or more.
- `p_min`: pressure head in m at or below which the flow is 0. Finite.
- `p_required`: pressure head in m at or above which the flow is the full demand. Finite and more than `p_min`.
- `pressure`: the pressure head in m. Finite. It is the fourth argument.
- `exponent`: power for the range between the two limits, no unit. Finite and more than 0.

**Result:** A pair `[q, dq/dp]`: the flow in m^3/s and its slope.

**It fails when:** `required` is not finite or is below 0. It also fails when a pressure is not finite, when `p_required` is not more than `p_min`, when `exponent` is not finite or is not more than 0, or when a result is not finite.

### tank_area

**In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_tank_area(const RmTank *tank, double *out, RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_tank_area" USING
               BY REFERENCE RM-TANK
               BY REFERENCE WS-OUT
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `tank`: the tank data. Elevation and levels in m, all finite, with 0 <= min_level <= init_level <= max_level. Diameter in m, finite and more than 0.

**Result:** The area in m^2.

**It fails when:** A field of the tank is out of range. It also fails when the area is not finite.

### tank_volume

**In plain words:** Tells you how much water a round tank holds at a given level.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_tank_volume(const RmTank *tank, double level, double *out, RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_tank_volume" USING
               BY REFERENCE RM-TANK
               BY VALUE LEVEL
               BY REFERENCE WS-OUT
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `tank`: the tank data, as for `tank_area`.
- `level`: water depth above the tank bottom in m. Finite and from `min_level` to `max_level`.

**Result:** The volume in m^3.

**It fails when:** A field of the tank is out of range. It also fails when `level` is not finite or is outside the limits, or when the volume is not finite.

### tank_step

**In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_tank_step(const RmTank *tank, double level, double inflow, double dt, double *out, RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_tank_step" USING
               BY REFERENCE RM-TANK
               BY VALUE LEVEL
               BY VALUE INFLOW
               BY VALUE DT
               BY REFERENCE WS-OUT
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `tank`: the tank data, as for `tank_area`.
- `level`: the present depth in m. Finite and from `min_level` to `max_level`.
- `inflow`: net flow into the tank in m^3/s. Finite. A negative value means the tank drains.
- `dt`: time step in s. Finite and more than 0.

**Result:** The new level in m. It stays between `min_level` and `max_level`.

**It fails when:** A field of the tank is out of range or `level` is out of range. It also fails when `inflow` is not finite, when `dt` is not finite or is not more than 0, or when the level is not finite.

### pattern_factor

**In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_pattern_factor(const double *factors, size_t factors_len, double step, double time, double *out, RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_pattern_factor" USING
               BY REFERENCE FACTORS
               BY VALUE FACTORS-LEN
               BY VALUE STEP
               BY VALUE TIME
               BY REFERENCE WS-OUT
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `factors`: the pattern, one or more values with no unit. Each value is finite and 0 or more.
- `step`: the time that one value lasts, in s. Finite and more than 0.
- `time`: the time in s. Finite and 0 or more.

**Result:** The multiplier, no unit.

**It fails when:** `factors` is empty or holds a bad value. It also fails when `step` is not finite or is not more than 0, when `time` is not finite or is below 0, or when the result is not finite.

### gga_solve

**In plain words:** Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_gga_solve(RmNetwork net, void (*loss)(size_t, double, double *, void *), void *ctx, RmOptions options, double *work, size_t work_len, double *heads, size_t heads_len, double *flows, size_t flows_len, RmStats *out, RmFluidnetworkErrorDetail *detail);
```

This function takes at least one struct by value. COBOL has no by-value group item, so the test program of this package does not call it. Call it from a small C wrapper that you link in, or use the plain functions of this page. `RMTYPES.cpy` has the layouts of the structs that exist there.

**Inputs:**
- `net`: the network: junctions (elevation in m, demand in m^3/s), fixed-head nodes (head in m) and pipes. All values are finite and the pipe data are valid.
- `loss`: a function that gives `[h, dh/dq]` for a pipe and a flow, for example one that calls `pipe_loss`.
- `options`: the stop rule. `tolerance` is finite and more than 0. `max_iterations` is 1 or more.
- `work`, `heads`, `flows`: buffers that you own. `work` holds at least `work_len` values. `heads` holds one value for each junction. `flows` holds one value for each pipe.

**Result:** The heads in m and the flows in m^3/s in your buffers, with the number of rounds and the last change.

**It fails when:** The network, the options or the buffer sizes are not valid. It also fails when a junction has no path of open pipes to a fixed-head node, when the solve does not settle within `max_iterations`, when a result is not finite, or when `loss` fails.

### eps_run

**In plain words:** Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_eps_run(RmEpsModel model, RmOptions options, RmEpsBuffers buffers, RmEpsResults results, RmFluidnetworkErrorDetail *detail);
```

This function takes at least one struct by value. COBOL has no by-value group item, so the test program of this package does not call it. Call it from a small C wrapper that you link in, or use the plain functions of this page. `RMTYPES.cpy` has the layouts of the structs that exist there.

**Inputs:**
- `model`: the network, the tanks, the demand pattern and the steps. Times in s, levels and heads in m, flows in m^3/s.
- `hydraulic_step` (in the model): length of one step in s. Finite and more than 0.
- `pattern_step` (in the model): length of one pattern value in s. Finite and more than 0.
- `steps` (in the model): number of steps. 1 or more. The pattern is not empty and has values of 0 or more.
- `options`: as for `gga_solve`.
- Buffers and result arrays that you own, with the sizes that the types `EpsBuffers` and `EpsResults` say.

**Result:** The heads, flows and tank levels for every step, in your arrays.

**It fails when:** A tank, the network, the pattern, a step, `steps`, the options or a buffer length is not valid. It also fails when the solve of a step fails, or when a time, demand, tank head or inflow is not finite. After an error the arrays hold partial values.

### inp_counts

**In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_inp_counts(const uint8_t *text, size_t text_len, RmInpCounts *out, RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_inp_counts" USING
               BY REFERENCE TEXT-BYTES
               BY VALUE TEXT-LEN
               BY REFERENCE RM-INP-COUNTS
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `text`: the file content as UTF-8 text. It is not a path.

**Result:** The number of junctions, reservoirs, tanks and pipes.

**It fails when:** A section header is bad, or a data line comes before any section. It does not check the numbers.

### inp_read

**In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_inp_read(const uint8_t *text, size_t text_len, RmInpTables tables, RmInpOptions *out, RmFluidnetworkErrorDetail *detail);
```

This function takes at least one struct by value. COBOL has no by-value group item, so the test program of this package does not call it. Call it from a small C wrapper that you link in, or use the plain functions of this page. `RMTYPES.cpy` has the layouts of the structs that exist there.

**Inputs:**
- `text`: the file content as UTF-8 text.
- `tables`: buffers that you own, with the lengths that `inp_counts` gave. Every number in the file must be finite in the number type.

**Result:** The ids, junctions, reservoirs, tanks and pipes in your buffers, with the flow unit and the loss formula of the file. The numbers are not converted. The default flow unit is gallons per minute.

**It fails when:** A buffer has the wrong length, or the file has a format error. After an error the buffers can hold partial values.

### flow_unit_factor

**In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_flow_unit_factor(int32_t units, double *out, RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_flow_unit_factor" USING
               BY VALUE UNITS
               BY REFERENCE WS-OUT
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `units`: the flow unit that `inp_read` returned (for example gallons per minute or litres per second).

**Result:** The factor. Multiply a file flow by it to get m^3/s.

**It fails when:** It never fails.

### work_len

**In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_work_len(size_t junctions, size_t pipes, size_t *out, RmFluidnetworkErrorDetail *detail);
```

In COBOL, a number by value is a `COMP-2` (a C double); a count is a `BINARY-DOUBLE UNSIGNED`. The status goes to `WS-RC`.

```cobol
           CALL "rm_fluidnetwork_work_len" USING
               BY VALUE JUNCTIONS
               BY VALUE PIPES
               BY REFERENCE WS-COUNT
               BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
```

**Inputs:**
- `junctions`: the number of junctions. A count, 0 or more.
- `pipes`: the number of pipes. A count, 0 or more. Keep both counts small enough that the result fits in the integer type.

**Result:** The length of the work buffer, as a count of values.

**It fails when:** It never fails. It does not check the counts.

### check_slices

**In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

**The call:** the C function is

```c
int32_t rm_fluidnetwork_check_slices(RmNetwork net, const double *work, size_t work_len, const double *heads, size_t heads_len, const double *flows, size_t flows_len, RmFluidnetworkErrorDetail *detail);
```

This function takes at least one struct by value. COBOL has no by-value group item, so the test program of this package does not call it. Call it from a small C wrapper that you link in, or use the plain functions of this page. `RMTYPES.cpy` has the layouts of the structs that exist there.

**Inputs:**
- `net`: the network. Only the counts of junctions and pipes are used.
- `work`: the work buffer. It holds at least `work_len` values. A longer buffer is fine.
- `heads`: one value for each junction. Fixed-head nodes are not counted.
- `flows`: one value for each pipe. Closed pipes are counted.

**Result:** Nothing, when all sizes are right.

**It fails when:** `work` is shorter than `work_len`, `heads` does not have one value for each junction, or `flows` does not have one value for each pipe. It checks them in this order.

Not in this language: `batch_kernel`, `force_scalar_kernel`, `reynolds_batch`, `minor_loss_batch`.

### Examples

The first program uses the tank functions `tank_area`, `tank_volume` and `tank_step`. Build it as shown in "Install". The numbers are test numbers.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TANKDEMO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMCONST.
       COPY RMTYPES.
       01 WS-RC     BINARY-LONG.
       01 WS-OUT    COMP-2.
       01 LEVEL     COMP-2.
       01 INFLOW    COMP-2.
       01 DT        COMP-2.
       PROCEDURE DIVISION.
           MOVE 0   TO RM-TANK-ELEVATION
           MOVE 2   TO RM-TANK-INIT-LEVEL
           MOVE 1   TO RM-TANK-MIN-LEVEL
           MOVE 5   TO RM-TANK-MAX-LEVEL
           MOVE 4   TO RM-TANK-DIAMETER
           CALL "rm_fluidnetwork_tank_area" USING
               BY REFERENCE RM-TANK BY REFERENCE WS-OUT
               BY REFERENCE RM-DETAIL RETURNING WS-RC
           END-CALL
           DISPLAY "area " WS-RC " " WS-OUT
           MOVE 3 TO LEVEL
           CALL "rm_fluidnetwork_tank_volume" USING
               BY REFERENCE RM-TANK BY VALUE LEVEL
               BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
           DISPLAY "volume " WS-RC " " WS-OUT
           MOVE 0.01 TO INFLOW
           MOVE 600  TO DT
           CALL "rm_fluidnetwork_tank_step" USING
               BY REFERENCE RM-TANK BY VALUE LEVEL BY VALUE INFLOW
               BY VALUE DT BY REFERENCE WS-OUT
               BY REFERENCE RM-DETAIL RETURNING WS-RC
           END-CALL
           DISPLAY "level " WS-RC " " WS-OUT
           STOP RUN.
```

Output:

```text
area +0000000000 12.56637061435917
volume +0000000000 37.69911184307752
level +0000000000 3.477464829275686
```

The second program uses `pump_curve_three_points`, `pattern_factor`, `flow_unit_factor` and `inp_counts`.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SMALLDEMO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMCONST.
       COPY RMTYPES.
       01 WS-RC     BINARY-LONG.
       01 WS-OUT    COMP-2.
       01 POINTS.
          05 POINTS-V COMP-2 OCCURS 6.
       01 CURVE.
          05 CURVE-V COMP-2 OCCURS 3.
       01 FACTORS.
          05 FACTORS-V COMP-2 OCCURS 3.
       01 FACTORS-LEN BINARY-DOUBLE UNSIGNED VALUE 3.
       01 STEP-S    COMP-2.
       01 TIME-S    COMP-2.
       01 UNITS     BINARY-LONG VALUE 0.
       01 TEXT-BYTES PIC X(40) VALUE "[JUNCTIONS]".
       01 TEXT-LEN  BINARY-DOUBLE UNSIGNED VALUE 11.
       PROCEDURE DIVISION.
           MOVE 0   TO POINTS-V(1)
           MOVE 60  TO POINTS-V(2)
           MOVE 0.05 TO POINTS-V(3)
           MOVE 50  TO POINTS-V(4)
           MOVE 0.1 TO POINTS-V(5)
           MOVE 30  TO POINTS-V(6)
           CALL "rm_fluidnetwork_pump_curve_three_points" USING
               BY REFERENCE POINTS BY REFERENCE CURVE
               BY REFERENCE RM-DETAIL RETURNING WS-RC
           END-CALL
           DISPLAY "curve " WS-RC " " CURVE-V(1) " " CURVE-V(2)
               " " CURVE-V(3)
           MOVE 0.8 TO FACTORS-V(1)
           MOVE 1.2 TO FACTORS-V(2)
           MOVE 1.0 TO FACTORS-V(3)
           MOVE 3600 TO STEP-S
           MOVE 4000 TO TIME-S
           CALL "rm_fluidnetwork_pattern_factor" USING
               BY REFERENCE FACTORS BY VALUE FACTORS-LEN
               BY VALUE STEP-S BY VALUE TIME-S
               BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
           DISPLAY "factor " WS-RC " " WS-OUT
           CALL "rm_fluidnetwork_flow_unit_factor" USING
               BY VALUE UNITS BY REFERENCE WS-OUT
               BY REFERENCE RM-DETAIL RETURNING WS-RC
           END-CALL
           DISPLAY "unit " WS-RC " " WS-OUT
           CALL "rm_fluidnetwork_inp_counts" USING
               BY REFERENCE TEXT-BYTES BY VALUE TEXT-LEN
               BY REFERENCE RM-INP-COUNTS BY REFERENCE RM-DETAIL
               RETURNING WS-RC
           END-CALL
           DISPLAY "counts " WS-RC " " RM-INP-COUNTS-JUNCTIONS
               " " RM-INP-COUNTS-PIPES
           STOP RUN.
```

Output (`inp_counts` finds no data line in a text of one section header):

```text
curve +0000000000 60 1153.675727381073 1.584962500721156
factor +0000000000 1.2
unit +0000000000 0.028316846592
counts +0000000000 00000000000000000000 00000000000000000000
```

## Functions without a `-U` entry

The program `cobol/test/plain_more.cob` calls these functions and checks the results: `event_step`, `node_mix`, `tank_fifo_outflow`, `tank_lifo_outflow`, `tank_fill_time`, `tank_event_time_lin`, `curve_tank_volume`, `curve_tank_level`, `curve_tank_fill_time`, `curve_tank_step`, `curve_tank_event_time_lin`, `controls_apply_time`, `controls_apply_pressure`, `controls_apply_rules`, `inp_length_factor`, `inp_diameter_factor`, `inp_pattern_read`, `inp_curve_read`, `inp_times_read`, `inp_pump_read`, `inp_valve_read`, `inp_counts`, `work_len` and `ldlt_solve`. It gives one invalid input to each. The copybook `RMTYPES.cpy` has the layouts `RM-INP-PUMP` and `RM-INP-VALVE`. Text arguments are data: pass the address of a text field and its length in bytes.

COBOL cannot offer these functions. `gga_solve` needs a C callback. `eps_run`, `eps_run_curve_euler`, `eps_run_curve_trap`, `inp_convert_si`, `inp_write`, `pipe_loss`, `inp_read` and `check_slices` take C structures by value, and a COBOL `CALL` cannot pass them. `sparse_pcg_solve` needs index arrays of C size_t pairs. `error_kind`, `error_kind_name` and `version` give library information.

## Release notes

The newest entry is first. Only changes that a COBOL user can see are listed.

- **Unreleased:** The page has a section for each function of the package, and names the functions that are not in this language.
- **Unreleased:** The first COBOL package is in the `cobol/` folder. Install it from the source.

## Source

The [source folder](https://github.com/ricemath/ricemath-fluid-network/tree/main/cobol) holds the package.

The measured tank fill and event forms are available in Rust. Their bindings come with a separate language task.
Not in this language: tank_fill_time_u, tank_event_time_lin_u, event_step_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
