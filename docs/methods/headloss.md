# Methods: headloss

## hazen_williams_resistance

r = L / B^n with B = K C (pi d^2/4) (d/4)^0.63, K = 0.849 and n = 1/0.54, so that h = r |Q|^n. SI units: L and d in m. The constants and the form are the Hazen-Williams formula in velocity form; the specs record it as a textbook formula that nobody here read from a source; gap. Range: L, d, C finite and > 0.

## hazen_williams_loss

h = L (|q|/B)^n sign(q); dh/dq = n L (|q|/B)^(n-1) / B, with B and n of `hazen_williams_resistance`. h has the sign of q. Same range and source state as above; gap.
