# ricemath-fluid-network for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-network/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-network/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-network/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-network/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

This package lets a PHP program use the ricemath-fluid-network library. The library calculates how water moves in a network of pipes: the head loss of a pipe, the friction of the pipe wall, the flow of a pump or an emitter, the level of a tank, the quality of the water, and the reading of a network text file. The package calls the C library of this project through the FFI extension of PHP. It adds no other package. It needs PHP 8.2 or later.

## Install

The package is not on a package index. Use these steps:

1. Copy the `php/` folder of this repository into your project.
2. Build the C library with cargo: `cargo build --release -p ricemath-fluid-network-capi`. The file is `target/release/libricemath_fluid_network_capi.so` (`.dylib` on macOS, `.dll` on Windows).
3. Tell the package where the library is. The package looks in this order: the environment variable `RICEMATH_FLUID_NETWORK_LIB` (the full path of the file), then the folder `php/lib/`, then the search path of the system. When none works, the exception names each place that was tried.
4. Add a Composer path repository to the `composer.json` of your project, and require the package:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/fluid-network": "*"}
}
```

The package name is `ricemath/fluid-network`. The namespace is `RiceMath\FluidNetwork`. The class `FluidNetwork` has one static method for each function of the C library.

### ffi.enable and a web server

The FFI extension must be on. In the command line, start PHP with `php -d ffi.enable=1 script.php`. The default value of `ffi.enable` is `preload`. With this value a normal script cannot use FFI. Only a preload script can. In a web server (PHP-FPM or Apache), do one of these:

- Set `ffi.enable=1` in `php.ini` for the pool that runs your program. Use this on a server that only you control.
- Keep `ffi.enable=preload` and set `opcache.preload` to a script that loads the package. Then the code of the package may use FFI, and the code of a request may not. Use this on a shared server.

## Quick start

The program below uses a plain call, a call with a pair result, a call with measured inputs, and a call that the library rejects. Save it as `example.php` in the folder that has the Composer `vendor/` folder. Run it with `php -d ffi.enable=1 example.php`.

<!-- example: php -->
```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\FluidNetwork\FluidNetwork;
use RiceMath\FluidNetwork\FluidNetworkException;
use RiceMath\FluidNetwork\Measured;

// A plain call: the Reynolds number of a flow.
$re = FluidNetwork::reynolds(0.1, 0.2, 1e-6);
printf("reynolds %.6f\n", $re);

// A call with a pair result: the head loss in m and its slope.
[$loss, $slope] = FluidNetwork::hazenWilliamsLoss(0.01, 1000.0, 0.3, 130.0);
printf("loss %.6f slope %.6f\n", $loss, $slope);

// A call with measured inputs: the result has a standard deviation and a note.
$m = FluidNetwork::reynoldsU(new Measured(0.1, 0.002), new Measured(0.2, 0.001), Measured::exact(1e-6));
printf("measured %.6f std_dev %.6f note %d (%s)\n", $m->value, $m->stdDev, $m->note, $m->noteText);

// A rejected call throws FluidNetworkException.
try {
    FluidNetwork::reynolds(0.1, 0.0, 1e-6);
} catch (FluidNetworkException $e) {
    printf("error %s at argument %d: %s\n", $e->kind->name, $e->argumentPosition, $e->field);
}
```

Output:

<!-- expected output of the example -->
```text
reynolds 636619.772368
loss 0.090476 slope 16.754810
measured 636619.772368 std_dev 13124.252824 note 0 (none)
error InvalidInput at argument 2: diameter
```

## Errors

A call that the library rejects throws `RiceMath\FluidNetwork\FluidNetworkException`. It is the only exception class of the package. Read these properties of it:

- `kind` is the error kind as an `ErrorKind`: `InvalidInput`, `Singular`, `NoConvergence`, `NoValue`, `Parse`, `NullPointer`, `Panic` or `UnknownError`. The kind `Library` means that the C library did not load.
- `argumentPosition` is the place of the faulty argument, counted from 1, or 0 when no argument is named.
- `expected`, `found` and `index` are counts. `expectedValue` and `foundValue` are values. Each is `null` when the library gives none.
- `field` and `reason` are text.

The program goes on after the exception.

## Results with a standard deviation

A function with an uncertain form has two more methods. The method with the suffix `U` takes one `Measured` for each input, in the same order as the plain call. `new Measured(0.1, 0.002)` is a value with its standard deviation. `Measured::exact(1e-6)` is a value with no deviation. The method gives a `MeasuredOut` (or a list of them when the function has more than one result) with `value`, `stdDev`, `note` and `noteText`.

The method with the suffix `Propagate` takes a list of values, a list of standard deviations, and optionally a correlation matrix and a flag for the gradient. It gives a `PropagateResult` with `outputs` and `gradient`.

Always read the `note` after a call. A call with a note is not an error. A `note` of 0 (`noteText` is `none`) means that there is nothing to report. A `near_limit` note means that an input is near the limit of its range, and the result may be less exact. An `unavailable` note means that the value and the deviation are `NAN`. The number of the input is in `note >> 8`, counted from 1. The plain call and the call with `U` give the same value. The guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md) has more.

## Functions

The units are SI: lengths and heads in m, flows in m^3/s, times in s, concentrations in mg/L. The `float` form of a function has the suffix `F32` in its name and works in single precision. The form with the suffix `U` or `Propagate` takes inputs with a standard deviation. A function with a result in `out` gives the result as the return value. A table, a slice or a struct that the C library needs is given as a list, a string or a `CData` object that you make with `FFI`. A list of numbers is a PHP array. A text is a PHP string. The `bulk` and `batch` calls follow the same rules. In the table, "Inputs" gives each input with its unit, and "Result" gives the result. A dash means no unit or a table of values.

<!-- php-functions:begin -->

| Function | PHP methods | Inputs | Result |
|---|---|---|---|
| `emitter_flow` | `emitterFlow`, `emitterFlowF32`, `emitterFlowPropagate`, `emitterFlowPropagateF32`, `emitterFlowU`, `emitterFlowF32U` | `coefficient` (-), `exponent` (1), `pressure` (m) | `out`: 2 values |
| `pressure_demand` | `pressureDemand`, `pressureDemandF32`, `pressureDemandPropagate`, `pressureDemandPropagateF32`, `pressureDemandU`, `pressureDemandF32U` | `required` (-), `p_min` (-), `p_required` (-), `pressure` (m), `exponent` (1) | `out`: 2 values |
| `reynolds` | `reynolds`, `reynoldsF32`, `reynoldsPropagate`, `reynoldsPropagateF32`, `reynoldsU`, `reynoldsF32U` | `q` (m^3/s), `diameter` (m), `viscosity` (m^2/s) | `out`: double |
| `darcy_friction_factor` | `darcyFrictionFactor`, `darcyFrictionFactorF32`, `darcyFrictionFactorPropagate`, `darcyFrictionFactorPropagateF32`, `darcyFrictionFactorU`, `darcyFrictionFactorF32U` | `re` (1), `rel_roughness` (1) | `out`: double |
| `darcy_weisbach_loss` | `darcyWeisbachLoss`, `darcyWeisbachLossF32`, `darcyWeisbachLossPropagate`, `darcyWeisbachLossPropagateF32`, `darcyWeisbachLossU`, `darcyWeisbachLossF32U` | `q` (m^3/s), `length` (m), `diameter` (m), `roughness` (m), `viscosity` (m^2/s) | `out`: 2 values |
| `colebrook_friction_factor` | `colebrookFrictionFactor`, `colebrookFrictionFactorF32`, `colebrookFrictionFactorPropagate`, `colebrookFrictionFactorPropagateF32`, `colebrookFrictionFactorU`, `colebrookFrictionFactorF32U` | `re` (1), `rel_roughness` (1) | `out`: 2 values |
| `churchill_friction_factor` | `churchillFrictionFactor`, `churchillFrictionFactorF32`, `churchillFrictionFactorPropagate`, `churchillFrictionFactorPropagateF32`, `churchillFrictionFactorU`, `churchillFrictionFactorF32U` | `re` (1), `rel_roughness` (1) | `out`: double |
| `haaland_friction_factor` | `haalandFrictionFactor`, `haalandFrictionFactorF32`, `haalandFrictionFactorPropagate`, `haalandFrictionFactorPropagateF32`, `haalandFrictionFactorU`, `haalandFrictionFactorF32U` | `re` (1), `rel_roughness` (1) | `out`: double |
| `hazen_williams_resistance` | `hazenWilliamsResistance`, `hazenWilliamsResistanceF32`, `hazenWilliamsResistancePropagate`, `hazenWilliamsResistancePropagateF32`, `hazenWilliamsResistanceU`, `hazenWilliamsResistanceF32U` | `length` (m), `diameter` (m), `c` (1) | `out`: double |
| `hazen_williams_loss` | `hazenWilliamsLoss`, `hazenWilliamsLossF32`, `hazenWilliamsLossPropagate`, `hazenWilliamsLossPropagateF32`, `hazenWilliamsLossU`, `hazenWilliamsLossF32U` | `q` (m^3/s), `length` (m), `diameter` (m), `c` (1) | `out`: 2 values |
| `work_len` | `workLen`, `workLenF32` | `junctions` (-), `pipes` (-) | `out`: size_t |
| `check_slices` | `checkSlices`, `checkSlicesF32` | `net` (-), `work` (-), `heads` (-), `flows` (-) | number |
| `ldlt_solve` | `ldltSolve`, `ldltSolveF32` | `a` (-), `b` (-), `scratch` (-) | number |
| `gga_solve` | `ggaSolve`, `ggaSolveF32` | `net` (-), `loss` (-), `ctx` (-), `options` (-), `work` (-), `heads` (-), `flows` (-) | `out`: RmStats |
| `inp_counts` | `inpCounts`, `inpCountsF32` | `text` (-) | `out`: RmInpCounts |
| `inp_read` | `inpRead`, `inpReadF32` | `text` (-), `tables` (-) | `out`: RmInpOptions |
| `flow_unit_factor` | `flowUnitFactor`, `flowUnitFactorF32` | `units` (-) | `out`: double |
| `manning_loss` | `manningLoss`, `manningLossF32`, `manningLossPropagate`, `manningLossPropagateF32`, `manningLossU`, `manningLossF32U` | `q` (m^3/s), `length` (m), `diameter` (m), `n` (1) | `out`: 2 values |
| `minor_loss` | `minorLoss`, `minorLossF32`, `minorLossPropagate`, `minorLossPropagateF32`, `minorLossU`, `minorLossF32U` | `q` (m^3/s), `diameter` (m), `k` (1) | `out`: 2 values |
| `pipe_loss` | `pipeLoss`, `pipeLossF32` | `law` (-), `pipe` (-), `q` (m^3/s) | `out`: 2 values |
| `pump_curve_one_point` | `pumpCurveOnePoint`, `pumpCurveOnePointF32`, `pumpCurveOnePointPropagate`, `pumpCurveOnePointPropagateF32`, `pumpCurveOnePointU`, `pumpCurveOnePointF32U` | `flow` (m^3/s), `head` (m) | `out`: 3 values |
| `pump_curve_three_points` | `pumpCurveThreePoints`, `pumpCurveThreePointsF32` | `points` (-) | `out`: 3 values |
| `pump_gain` | `pumpGain`, `pumpGainF32`, `pumpGainPropagate`, `pumpGainPropagateF32`, `pumpGainU`, `pumpGainF32U` | `curve` (-), `speed` (1), `q` (m^3/s) | `out`: 2 values |
| `pump_flow_at_head` | `pumpFlowAtHead`, `pumpFlowAtHeadF32`, `pumpFlowAtHeadPropagate`, `pumpFlowAtHeadPropagateF32`, `pumpFlowAtHeadU`, `pumpFlowAtHeadF32U` | `curve` (-), `speed` (1), `head` (m) | `out`: 2 values |
| `tank_area` | `tankArea`, `tankAreaF32` | `tank` (-) | `out`: double |
| `tank_volume` | `tankVolume`, `tankVolumeF32` | `tank` (-), `level` (m) | `out`: double |
| `tank_step` | `tankStep`, `tankStepF32` | `tank` (-), `level` (m), `inflow` (m^3/s), `dt` (s) | `out`: double |
| `pattern_factor` | `patternFactor`, `patternFactorF32` | `factors` (-), `step` (s), `time` (s) | `out`: double |
| `curve_tank_volume` | `curveTankVolume`, `curveTankVolumeF32` | `curve` (-), `level` (m) | `out`: double |
| `curve_tank_level` | `curveTankLevel`, `curveTankLevelF32` | `curve` (-), `volume` (m^3) | `out`: double |
| `tank_fill_time` | `tankFillTime`, `tankFillTimeF32` | `tank` (-), `level` (m), `inflow` (m^3/s) | `out`: double |
| `curve_tank_fill_time` | `curveTankFillTime`, `curveTankFillTimeF32` | `curve` (-), `level` (m), `inflow` (m^3/s) | `out`: double |
| `curve_tank_step` | `curveTankStep`, `curveTankStepF32` | `curve` (-), `level` (m), `inflow` (m^3/s), `dt` (s) | `out`: double |
| `eps_run` | `epsRun`, `epsRunF32` | `model` (-), `options` (-), `buffers` (-), `results` (-) | number |
| `eps_run_curve_euler` | `epsRunCurveEuler`, `epsRunCurveEulerF32` | `model` (-), `curves` (-), `options` (-), `buffers` (-), `results` (-) | number |
| `eps_run_curve_trap` | `epsRunCurveTrap`, `epsRunCurveTrapF32` | `model` (-), `curves` (-), `options` (-), `buffers` (-), `results` (-) | number |
| `controls_apply_time` | `controlsApplyTime`, `controlsApplyTimeF32` | `elevations` (-), `fixed` (-), `simple` (-), `rules` (-), `previous` (-), `has_previous` (-), `time` (s), `links` (-), `scratch` (-) | `out`: size_t |
| `controls_apply_pressure` | `controlsApplyPressure`, `controlsApplyPressureF32` | `elevations` (-), `fixed` (-), `simple` (-), `rules` (-), `heads` (-), `links` (-), `scratch` (-) | `out`: size_t |
| `controls_apply_rules` | `controlsApplyRules`, `controlsApplyRulesF32` | `elevations` (-), `fixed` (-), `simple` (-), `rules` (-), `heads` (-), `time` (s), `links` (-), `next` (-), `scratch` (-) | `out`: size_t |
| `bulk_decay` | `bulkDecay`, `bulkDecayF32`, `bulkDecayPropagate`, `bulkDecayPropagateF32`, `bulkDecayU`, `bulkDecayF32U` | `c0` (mg/L), `k` (1), `time` (s) | `out`: double |
| `wall_rate_first_order` | `wallRateFirstOrder`, `wallRateFirstOrderF32`, `wallRateFirstOrderPropagate`, `wallRateFirstOrderPropagateF32`, `wallRateFirstOrderU`, `wallRateFirstOrderF32U` | `kw` (-), `kf` (-), `radius` (m) | `out`: double |
| `node_mix` | `nodeMix`, `nodeMixF32` | `flows` (-), `concs` (-), `len` (-) | `out`: double |
| `pipe_travel_time` | `pipeTravelTime`, `pipeTravelTimeF32`, `pipeTravelTimePropagate`, `pipeTravelTimePropagateF32`, `pipeTravelTimeU`, `pipeTravelTimeF32U` | `length` (m), `diameter` (m), `flow` (m^3/s) | `out`: double |
| `pipe_step_outlet_lag` | `pipeStepOutletLag`, `pipeStepOutletLagF32`, `pipeStepOutletLagPropagate`, `pipeStepOutletLagPropagateF32`, `pipeStepOutletLagU`, `pipeStepOutletLagF32U` | `c_old` (mg/L), `c_new` (mg/L), `k` (1), `travel_time` (s), `time` (s) | `out`: double |
| `tank_cmix_step` | `tankCmixStep`, `tankCmixStepF32`, `tankCmixStepPropagate`, `tankCmixStepPropagateF32`, `tankCmixStepU`, `tankCmixStepF32U` | `volume` (m^3), `conc` (mg/L), `c_in` (mg/L), `inflow` (m^3/s), `outflow` (m^3/s), `dt` (s) | `out`: double |
| `tank_fifo_outflow` | `tankFifoOutflow`, `tankFifoOutflowF32` | `volumes` (-), `concs` (-), `len` (-), `out_volume` (-) | `out`: double |
| `tank_lifo_outflow` | `tankLifoOutflow`, `tankLifoOutflowF32` | `volumes` (-), `concs` (-), `len` (-), `out_volume` (-) | `out`: double |
| `tank_event_time_lin` | `tankEventTimeLin`, `tankEventTimeLinF32` | `tank` (-), `level` (m), `target` (m), `inflow` (m^3/s) | `out`: 2 values |
| `curve_tank_event_time_lin` | `curveTankEventTimeLin`, `curveTankEventTimeLinF32` | `curve` (-), `level` (m), `target` (m), `inflow` (m^3/s) | `out`: 2 values |
| `event_step` | `eventStep`, `eventStepF32` | `dt` (s), `event` (-), `has_event` (-) | `out`: double |
| `inp_pattern_read` | `inpPatternRead`, `inpPatternReadF32` | `text` (-), `id` (-), `out` (-) | `count`: size_t |
| `inp_curve_read` | `inpCurveRead`, `inpCurveReadF32` | `text` (-), `id` (-), `out` (-) | `count`: size_t |
| `inp_pump_read` | `inpPumpRead`, `inpPumpReadF32` | `text` (-), `index` (-) | `out`: RmInpPump |
| `inp_valve_read` | `inpValveRead`, `inpValveReadF32` | `text` (-), `index` (-) | `out`: RmInpValve |
| `inp_times_read` | `inpTimesRead`, `inpTimesReadF32` | `text` (-) | `out`: RmInpTimes |
| `inp_length_factor` | `inpLengthFactor`, `inpLengthFactorF32` | `units` (-) | `out`: double |
| `inp_diameter_factor` | `inpDiameterFactor`, `inpDiameterFactorF32` | `units` (-) | `out`: double |
| `inp_convert_si` | `inpConvertSi`, `inpConvertSiF32` | `units` (-), `tables` (-) | number |
| `inp_write` | `inpWrite`, `inpWriteF32` | `options` (-), `tables` (-), `out` (-) | `written`: size_t |
| `hazen_williams_loss_rhw` | `hazenWilliamsLossRhw`, `hazenWilliamsLossRhwF32`, `hazenWilliamsLossRhwPropagate`, `hazenWilliamsLossRhwPropagateF32`, `hazenWilliamsLossRhwU`, `hazenWilliamsLossRhwF32U` | `q` (m^3/s), `length` (m), `diameter` (m), `c` (1) | `out`: 2 values |
| `darcy_weisbach_loss_cw` | `darcyWeisbachLossCw`, `darcyWeisbachLossCwF32`, `darcyWeisbachLossCwPropagate`, `darcyWeisbachLossCwPropagateF32`, `darcyWeisbachLossCwU`, `darcyWeisbachLossCwF32U` | `q` (m^3/s), `length` (m), `diameter` (m), `roughness` (m), `viscosity` (m^2/s) | `out`: 2 values |
| `sparse_pcg_solve` | `sparsePcgSolve`, `sparsePcgSolveF32` | `row_ptr` (-), `col` (-), `val` (-), `nnz` (-), `b` (-), `n` (1), `x` (-), `work` (-), `tol` (-), `max_iter` (-) | `out`: size_t |
| `error_kind` | `errorKind` | `code` (-) | number |
| `error_kind_name` | `errorKindName` | `code` (-) | text |
| `version` | `version` | none | text |
| `note_text` | `noteText` | `note` (-) | text |

### check_slices

**In plain words:** Checks that your buffers have the right sizes for a network solve. Use it to find a size mistake before you start the solve.

PHP: `FluidNetwork::checkSlices`

### work_len

**In plain words:** Tells you how many values the work buffer of a network solve must hold. Use it before you call `gga_solve`.

PHP: `FluidNetwork::workLen`

### batch_kernel

**In plain words:** Report the Rust batch implementation. Returns `"scalar"` without the `simd` feature. With the `simd` feature on, it returns `"avx2"` on an x86-64 processor that has AVX2, `"neon"` on an ARM64 processor, and `"scalar"` on any other processor.

Not in this language: batch_kernel

### minor_loss_batch

**In plain words:** Calculate a minor loss and its flow derivative for each flow, diameter and coefficient in slices. Pass a mutable slice of `Result<[T; 2], Error>`. Units and input rules follow `minor_loss`.

Not in this language: minor_loss_batch

### reynolds_batch

**In plain words:** Calculate a Reynolds number for each flow, diameter and viscosity in slices. Pass a mutable slice of `Result<T, Error>`. Units and input rules follow `reynolds`.

Not in this language: reynolds_batch

### darcy_friction_factor

**In plain words:** Tells you how much the pipe wall resists the flow. You need it when you want the friction factor alone, before you compute a loss.

PHP: `FluidNetwork::darcyFrictionFactor`

### darcy_weisbach_loss

**In plain words:** Tells you how much head the water loses in a pipe, when you know the wall roughness in m and the viscosity of the water. Use it when the water is not cold clean water, or when the flow is very slow.

PHP: `FluidNetwork::darcyWeisbachLoss`

### reynolds

**In plain words:** Tells you if the flow in a full pipe is smooth or turbulent. A small value means smooth flow. A large value means turbulent flow.

PHP: `FluidNetwork::reynolds`

### emitter_flow

**In plain words:** Tells you how much water leaves through an emitter, such as a nozzle or a leak, at a given pressure. The flow grows with the pressure and has no upper limit.

PHP: `FluidNetwork::emitterFlow`

### pressure_demand

**In plain words:** Tells you how much water a node can give when the pressure is low. The node gives nothing at or below a minimum pressure. It gives the full demand at or above a required pressure.

PHP: `FluidNetwork::pressureDemand`

### eps_run

**In plain words:** Runs a network through time and gives the heads, flows and tank levels at each step. Use it to see a day of changing demand and of tank filling.

PHP: `FluidNetwork::epsRun`

### gga_solve

**In plain words:** Finds the head at each junction and the flow in each pipe of a network, for one moment in time. Use it to see how water spreads in a network when the demands are known.

PHP: `FluidNetwork::ggaSolve`

### hazen_williams_loss

**In plain words:** Tells you how much head the water loses in a pipe at a given flow, when you know the roughness number C of the pipe. Use it for clean water in pipes with a known C value.

PHP: `FluidNetwork::hazenWilliamsLoss`

### hazen_williams_resistance

**In plain words:** Gives one number that describes how much a pipe resists the flow. You need it when you want to write the loss as a simple power of the flow.

PHP: `FluidNetwork::hazenWilliamsResistance`

### flow_unit_factor

**In plain words:** Gives the number that turns a flow in a file unit into m^3/s. You need it because files often use gallons or litres, not m^3/s.

PHP: `FluidNetwork::flowUnitFactor`

### inp_counts

**In plain words:** Counts the nodes and pipes in the text of a network file. You need it to know how big your buffers must be before you read the file.

PHP: `FluidNetwork::inpCounts`

### inp_read

**In plain words:** Reads a network from the text of a network file into your buffers. Use it to load a network that you made in another tool.

PHP: `FluidNetwork::inpRead`

### pipe_loss

**In plain words:** Tells you the total head loss of one pipe, with its fittings, by the law that you choose. Use it as the loss rule of a network solve.

PHP: `FluidNetwork::pipeLoss`

### manning_loss

**In plain words:** Tells you how much head the water loses in a full pipe, when you know the Manning roughness number n of the pipe wall.

PHP: `FluidNetwork::manningLoss`

### minor_loss

**In plain words:** Tells you how much head the water loses in a fitting, such as a bend or a valve. Use it for the fitting alone.

PHP: `FluidNetwork::minorLoss`

### pump_curve_one_point

**In plain words:** Builds a pump curve from one design point. Use it when you know only the flow and the head at which the pump is meant to work.

PHP: `FluidNetwork::pumpCurveOnePoint`

### pump_curve_three_points

**In plain words:** Builds a pump curve from three measured points. Use it when you have a no-flow point and two more points from the data sheet of the pump.

PHP: `FluidNetwork::pumpCurveThreePoints`

### pump_gain

**In plain words:** Tells you how much head a pump adds at a given flow and speed. You need it to put a pump in a network.

PHP: `FluidNetwork::pumpGain`

### force_scalar_kernel

**In plain words:** Force the scalar batch kernel for tests. It exists only with the `simd` feature. Pass `true` to force it and `false` to allow the vector kernel.

Not in this language: force_scalar_kernel

### pattern_factor

**In plain words:** Tells you the demand multiplier for a time, from a pattern that repeats. For example, it can give a high value in the morning and a low value at night.

PHP: `FluidNetwork::patternFactor`

### tank_area

**In plain words:** Tells you the floor area of a round tank. You need it to turn a flow into a change of level.

PHP: `FluidNetwork::tankArea`

### tank_step

**In plain words:** Tells you the new water level of a tank after some time at a given inflow. Use it to move a tank forward in time.

PHP: `FluidNetwork::tankStep`

### tank_volume

**In plain words:** Tells you how much water a round tank holds at a given level.

PHP: `FluidNetwork::tankVolume`

<!-- php-functions:end -->

## Release notes

The newest entry is first.

- First PHP release: all functions of the C library, with a loader, an exception class, results with a standard deviation and their note, and tests.

The measured tank fill and event forms are available in Rust. Their bindings come with a separate language task.
Not in this language: tank_fill_time_u, tank_event_time_lin_u, event_step_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
