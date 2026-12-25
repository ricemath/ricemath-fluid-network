# Methods: eps

## eps_run

Runs the network over `model.steps` fixed hydraulic steps of length dt. At step s each demand is the base demand times `pattern_factor(pattern, pattern_step, dt * s)`, and each tank is a fixed head (its level plus its elevation). Each step calls `gga_solve` with the loss closure `pipe_loss(law, pipes[k], q)` and writes the heads and flows of step s to row s of the results. Then, for each tank i, inflow = the sum of the flows of pipes that end at the tank minus the flows of pipes that start at it, and the level moves by `tank_step(tank, level, inflow, dt)`. The final levels go to the results. Scope: fixed steps (no shorter step when a tank fills or empties); a full or empty tank keeps its level at the limit and its pipes stay open. The method is the usual explicit extended-period simulation; no source was read and no derivation is written; gap.
