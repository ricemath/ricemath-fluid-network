# Methods: eps

## eps_run

Definition. The run is a list of steady states, one for each fixed step s = 0..steps-1 of length dt, with the tank volume balance dV/dt = inflow between them. At step s each demand is the base demand times `pattern_factor(pattern, pattern_step, dt * s)`, and each tank is a fixed head (its level plus its elevation). Each step calls `gga_solve` with the loss closure `pipe_loss(law, pipes[k], q)` and writes the heads and flows of step s to row s of the results. Then, for each tank i, inflow = the sum of the flows of pipes that end at the tank minus the flows of pipes that start at it, and the level moves by `tank_step(tank, level, inflow, dt)` (explicit Euler on the volume). The final levels go to the results. Scope: fixed steps (no shorter step when a tank fills or empties); a full or empty tank keeps its level at the limit and its pipes stay open.
