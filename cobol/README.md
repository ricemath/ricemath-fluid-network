# ricemath-fluid-network for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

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

The entries ending in `-U` exist for: `reynolds`, `darcy_friction_factor`, `colebrook_friction_factor`, `churchill_friction_factor`, `haaland_friction_factor`, `darcy_weisbach_loss`, `emitter_flow`, `pressure_demand`, `hazen_williams_resistance`, `hazen_williams_loss`, `manning_loss`, `minor_loss`, `pump_curve_one_point`, `pump_gain`, `pump_flow_at_head`, `bulk_decay`, `wall_rate_first_order`, `pipe_travel_time`, `pipe_step_outlet_lag`, `tank_cmix_step`, `hazen_williams_loss_rhw` and `darcy_weisbach_loss_cw`. The paragraph name is `RM-` plus the function name in capitals with hyphens, plus `-U`.

## Functions without a `-U` entry

The program `cobol/test/plain_more.cob` calls these functions and checks the results: `event_step`, `node_mix`, `tank_fifo_outflow`, `tank_lifo_outflow`, `tank_fill_time`, `tank_event_time_lin`, `curve_tank_volume`, `curve_tank_level`, `curve_tank_fill_time`, `curve_tank_step`, `curve_tank_event_time_lin`, `controls_apply_time`, `controls_apply_pressure`, `controls_apply_rules`, `inp_length_factor`, `inp_diameter_factor`, `inp_pattern_read`, `inp_curve_read`, `inp_times_read`, `inp_pump_read`, `inp_valve_read`, `inp_counts`, `work_len` and `ldlt_solve`. It gives one invalid input to each. The copybook `RMTYPES.cpy` has the layouts `RM-INP-PUMP` and `RM-INP-VALVE`. Text arguments are data: pass the address of a text field and its length in bytes.

COBOL cannot offer these functions. `gga_solve` needs a C callback. `eps_run`, `inp_convert_si`, `inp_write`, `pipe_loss`, `inp_read` and `check_slices` take C structures by value, and a COBOL `CALL` cannot pass them. `sparse_pcg_solve` needs index arrays of C size_t pairs. `error_kind`, `error_kind_name` and `version` give library information.
