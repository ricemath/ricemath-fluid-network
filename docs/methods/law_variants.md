# Methods: law_variants

## hazen_williams_loss_rhw

h = 10.67 L |q|^1.852 / (C^1.852 d^4.87) with the sign of q; dh/dq = 1.852 |h|/|q|. SI units. The rounded textbook form of the Hazen-Williams formula; nobody here read a source; gap. Range: q finite; L, d, C > 0.

## darcy_weisbach_loss_cw

h = f (L/d) v|v|/(2g), v = q/A, Re = |v| d/nu. For Re <= 2000, f = 64/Re; for Re >= 4000, f is the Colebrook-White root (`colebrook_friction_factor`). Between the two, the code uses the transition that its documentation states. Gap: Colebrook (1939) was not read.

The functions `*_u` and `*_propagate` are the measured-input and gradient forms: the value has the bits of the plain result. They have same-as entries.
