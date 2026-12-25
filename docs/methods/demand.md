# Methods: demand

## emitter_flow

q = C p^gamma for p > 0, and q = 0 for p <= 0; the slope is gamma C p^(gamma-1) for p > 0 and 0 otherwise. p is a pressure head in m, q in m^3/s, C in m^3/s at 1 m. Range: C >= 0 and gamma > 0, both finite; p finite. Errors: `InvalidInput`, and `NoValue` for a result that is not finite. The orifice law q = C p^gamma is the definition of the emitter model of this crate.

## pressure_demand

q = 0 for p <= p_min; q = required for p >= p_required; between the limits q = required x^gamma with x = (p - p_min)/(p_required - p_min). The slope is 0 outside the open interval and gamma required x^(gamma-1)/(p_required - p_min) inside. Range: required >= 0, p_required > p_min, gamma > 0. The method is published in Wagner, Shamir and Marks (1988); nobody here read it; gap.
