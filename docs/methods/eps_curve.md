# Methods: eps_curve

## eps_run_curve_euler

The run of `eps_run` for tanks whose area changes with the level. Each tank has a table of (level, volume) points. The level step is explicit Euler: `curve_tank_step` adds inflow times dt to the stored volume and interpolates the resulting level from the table. No source was read; gap.

## eps_run_curve_trap

The run of `eps_run_curve_euler` with the trapezoidal level step: the network is solved twice in each step (at the start and at the predicted end) and the volume change uses the mean of the two tank inflows. No source was read; gap.
