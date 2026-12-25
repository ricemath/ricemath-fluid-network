# Methods: pump

## pump_curve_one_point

Rule of this crate for one design point (flow Q, head H): [h0, r, c] = [4H/3, H/(3Q^2), 2], that is h = h0 - r q^2 with shutoff 4/3 of the design head and zero head at twice the design flow. Check: h(Q) = 4H/3 - H/3 = H, and h(2Q) = 4H/3 - 4H/3 = 0. Range: Q and H finite and > 0. A definition.

## pump_curve_three_points

Derivation. The curve is h = h0 - r q^c through (0, h0), (q1, h1), (q2, h2). From the second point, r q1^c = h0 - h1. From the third, r q2^c = h0 - h2. Divide: (q2/q1)^c = (h0 - h2)/(h0 - h1). Since h0 - h2 = (h0 - h1) + (h1 - h2), the ratio is 1 + (h1 - h2)/(h0 - h1) and c = ln(1 + (h1 - h2)/(h0 - h1)) / ln(q2/q1). With q2/q1 = 1 + (q2 - q1)/q1 this is the code form with `ln_1p`. Then r = (h0 - h1)/q1^c. Range: 0 < q1 < q2 and h0 > h1 > h2 >= 0 (so both logarithms are defined and c > 0). Errors: `InvalidInput`, `NoValue`.

## pump_gain

h(q, s) = s^2 h(q/s, 1) = s^2 (h0 - r (q/s)^c) for speed ratio s; the slope follows by the chain rule: dh/dq = -s r c (q/s)^(c-1) ... as the code evaluates it. Range: h0 > 0, r >= 0, c > 0, s > 0, q >= 0. The affinity laws are textbook; nobody here read a source; gap.

## pump_flow_at_head

Derivation. Start from the curve of `pump_gain`: H = s^2 (h0 - r (q/s)^c). Solve for q: (q/s)^c = (h0 - H/s^2)/r, so q = s ((h0 - H/s^2)/r)^(1/c). The slope: dq/dH = -(1/c) (s/ s^2) (1/r) ((h0 - H/s^2)/r)^(1/c - 1). It exists only for H < s^2 h0 (below shutoff): at or above shutoff the function returns `NoValue`. Range: head finite and >= 0, others as `pump_gain`.
