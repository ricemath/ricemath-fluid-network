# Methods: manning

## manning_loss

Derivation. The Manning law is empirical: v = R^(2/3) S^(1/2) / n, with the hydraulic radius R and the slope S = h/L; it is taken here as the definition of the roughness n (s/m^(1/3)). A full round pipe has R = A/(wetted perimeter) = (pi d^2/4)/(pi d) = d/4. Solve for S: S = (n v)^2 / R^(4/3). The code first forms s = A R^(2/3) and v' = n q / s, which is n v / R^(2/3) with v = q/A, so S = v'^2. Give the sign of the flow: h = L v' |v'| = L n^2 q |q| / (A^2 R^(4/3)), odd in q. Slope: d(v'|v'|)/dq = 2 |v'| n / s, so dh/dq = 2 L n |v'| / s = 2 L n^2 |q| / (A^2 R^(4/3)), even in q and zero at q = 0. Flow in m^3/s, lengths and head in m. Range: L, d, n > 0, q finite. `NoValue` when a result is not finite.
