# Methods: eps_curve

## eps_run_curve_euler

Like `eps_run` for tanks whose area changes with the level. Each tank has a table of level and volume. The level step is explicit Euler: the new volume is the old volume plus (inflow - outflow) dt, and the level comes from the table by interpolation. No source was read; gap.

## eps_run_curve_trap

Like `eps_run_curve_euler` with the trapezoidal level step: the network is solved twice in each step, and the volume change uses the mean of the two net flows. No source was read; gap.
