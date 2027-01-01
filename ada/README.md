# Ada fluid network API

The generic `Ricemath_Fluid_Network` package accepts `Float` or `Long_Float`.
Instantiate its child packages for the operations you need. Arrays and scratch
storage belong to the caller. See [the Ada API page](../docs/ada.md) for input
rules, results and examples.

The following C function names use package-qualified Ada names. The prefix
`Ricemath_Fluid_Network` is omitted here.

| C function | Ada name |
| --- | --- |
| controls_apply_pressure | Controls.Apply_Pressure |
| controls_apply_rules | Controls.Apply_Rules |
| controls_apply_time | Controls.Apply_Time |
| eps_run | Eps.Run |
| eps_run_curve_euler | Eps.Run_Curve_Euler |
| eps_run_curve_trap | Eps.Run_Curve_Trap |
| inp_convert_si | Inp.Convert_Si |
| inp_curve_read | Inp.Curve_Read |
| inp_diameter_factor | Inp.Diameter_Factor |
| inp_length_factor | Inp.Length_Factor |
| inp_pattern_read | Inp.Pattern_Read |
| inp_pump_read | Inp.Pump_Read |
| inp_read | Inp.Read |
| inp_times_read | Inp.Times_Read |
| inp_valve_read | Inp.Valve_Read |
| inp_write | Inp.Write |
| pipe_loss | Loss.Pipe_Loss |

`Loss.Pipe_Loss (Loss_Law, Item, Q)` returns the major and minor head loss
and their flow derivative as a `Pair_Result`. `Law` selects Hazen-Williams,
Darcy-Weisbach (with viscosity), or Chezy-Manning. The pipe's roughness follows
that selection. Pipe lengths are in m and flow is in m^3/s. The function checks
law, pipe fields, then flow; errors name `law`, `pipe`, or `q`. Nonfinite
results return `No_Value`. Node indices and open status are ignored.

The AUnit runner `tests/run_tests.adb` exercises both precisions.
`tests/loss_checks.adb` replays every generated `pipe_loss` row from
`tests/fixtures/values.tsv` and `values_f32.tsv`, including invalid inputs.
The other packages retain their existing tests.
