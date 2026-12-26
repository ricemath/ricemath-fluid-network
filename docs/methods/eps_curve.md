# Methods: eps_curve

## eps_run_curve_euler

Definition. The run of `eps_run` for tanks whose area changes with the level. Each tank has a table of (level, volume) points; an empty table means the tank keeps its cylinder. The tank balance is dV/dt = inflow between the steady states. Euler: V1 = V0 + dt q(V0); the error of one step is of order dt^2 and the global error of order dt (Taylor). `curve_tank_step` adds inflow times dt to the stored volume and finds the level from the table by linear interpolation. The tables must be valid over the level limits of the tank, else `InvalidInput` for `curves`.

## eps_run_curve_trap

Definition. The run of `eps_run_curve_euler` with the trapezoidal volume step: V1 = V0 + dt (q(V0) + q(V1 predicted))/2, where V1 predicted is the Euler step. The network is solved twice in each step (at the start and at the predicted end) and the volume change uses the mean of the two tank inflows. The error of one step is of order dt^3 and the global error of order dt^2 (Taylor). The level comes from the volume by linear interpolation in the table.
