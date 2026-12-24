# Choose a pipe network hydraulics function

Find Rust functions for pipe head loss and network heads in m, flow in m^3/s, tank levels in m and time in s.
Choose a task below; each guide includes units, input rules, errors and measured fixture agreement.

## Compute pipe head loss and its derivative

- [Compute Hazen-Williams pipe head loss](hazen-williams-head-loss.md): Compute resistance, signed loss and slope from Hazen-Williams C.
- [Compute Darcy-Weisbach pipe head loss](darcy-weisbach-head-loss.md): Compute Reynolds number, Darcy friction factor and loss with viscosity and roughness.
- [Compute Chezy-Manning head loss in a full pipe](manning-full-pipe-head-loss.md): Compute full circular pipe loss from Manning n.
- [Compute fitting head loss from a minor-loss coefficient](minor-loss-from-coefficient.md): Compute local loss from a dimensionless K.
- [Select a pipe head loss law and include fittings](select-pipe-head-loss-law.md): Combine a selected major loss law with each pipe's minor loss.

## Compute pump gain and pressure-dependent outflow

- [Fit a pump curve and compute head gain](pump-curve-and-head-gain.md): Fit one or three points and apply relative-speed affinity laws.
- [Compute emitter flow and pressure-driven demand](emitter-flow-and-pressure-demand.md): Evaluate emitter outflow or capped junction demand and pressure derivatives.

## Solve steady-state flows or step tank levels

- [Solve steady-state pipe network heads and flows](solve-steady-state-network.md): Supply a model, loss closure and buffers to the Todini-Pilati gradient solver.
- [Step cylindrical tank levels and repeat demand patterns](tank-levels-and-demand-patterns.md): Compute tank geometry, explicit level updates and repeating demand multipliers.
- [Run an extended-period hydraulic simulation](run-extended-period-simulation.md): Run fixed hydraulic steps with pattern demands and cylindrical tanks.

## Read an EPANET input file without changing its units

- [Read EPANET input records and convert flow units](read-epanet-input-file.md): Count and read the supported .inp subset while preserving file units.

## Know how far a result can be wrong

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): Give each measured input a std_dev and get the std_dev of the result. Plain calls do not change.

## Which function do I need?

| Question or synonym | Function | Guide |
|---|---|---|
| What is pipe resistance or loss from C? | hazen_williams_resistance, hazen_williams_loss | [Hazen-Williams](hazen-williams-head-loss.md) |
| What are Re, Darcy f or Swamee-Jain friction and loss? | reynolds, darcy_friction_factor, darcy_weisbach_loss | [Darcy-Weisbach](darcy-weisbach-head-loss.md) |
| How do I use Manning n or Chezy-Manning for a full pipe? | manning_loss | [Manning](manning-full-pipe-head-loss.md) |
| What is fitting, local or minor loss from K? | minor_loss | [Fitting loss](minor-loss-from-coefficient.md) |
| How do I include fittings in a selected pipe law? | pipe_loss, Law | [Combined loss](select-pipe-head-loss-law.md) |
| How do I fit pump points or change pump speed? | pump_curve_one_point, pump_curve_three_points, pump_gain | [Pump head gain](pump-curve-and-head-gain.md) |
| What is emitter or orifice flow, or Wagner-Shamir-Marks demand? | emitter_flow, pressure_demand | [Pressure-dependent outflow](emitter-flow-and-pressure-demand.md) |
| What are cylindrical tank area, water volume or next level? | tank_area, tank_volume, tank_step | [Tank levels](tank-levels-and-demand-patterns.md) |
| Which repeating demand multiplier applies now? | pattern_factor | [Demand patterns](tank-levels-and-demand-patterns.md) |
| How do I solve steady heads and flows or size workspace? | gga_solve, work_len, check_slices | [Global gradient solve](solve-steady-state-network.md) |
| How do heads, flows and tank levels change over time (EPS)? | eps_run | [Extended period](run-extended-period-simulation.md) |
| How do I count or read an EPANET .inp file? | inp_counts, inp_read | [Input reader](read-epanet-input-file.md) |
| How do I convert input flow units to m^3/s? | flow_unit_factor | [Flow conversion](read-epanet-input-file.md) |

All README hydraulic task groups have guides. For shared model checks and the dense linear solver,
see the [public API map](../../README.md#find-a-function-by-quantity-and-method).
Pump curves and pressure-dependent outflows are standalone functions, outside the built-in network solve.
See the [scope](../../PLAN.md#scope-of-release-01-decisions-the-owner-can-change) and
[validation report](../validation-report.json) before interpreting results.
