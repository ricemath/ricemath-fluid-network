# Methods: eps

## eps_run

Runs the network over `model.steps` fixed hydraulic steps of length dt. At step s each demand is the base demand times the pattern factor at time dt s. Each tank is a fixed head equal to its level; after each solve (`gga_solve`) the tank level moves by the explicit Euler mass balance dV = (inflow - outflow) dt with the level from the tank geometry. The results go to the caller slices. The method is the usual explicit extended-period simulation. No source was read and no derivation is written; gap.
