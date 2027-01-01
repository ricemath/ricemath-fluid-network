# Methods: pump

## pump_curve_one_point

Rule of this crate for one design point (flow Q, head H): [h0, r, c] = [4H/3, H/(3Q^2), 2], that is h = h0 - r q^2 with shutoff 4/3 of the design head and zero head at twice the design flow. Check: h(Q) = 4H/3 - H/3 = H, and h(2Q) = 4H/3 - 4H/3 = 0. Range: Q and H finite and > 0. A definition.

## pump_curve_three_points

Derivation. The curve is h = h0 - r q^c through (0, h0), (q1, h1), (q2, h2). From the second point, r q1^c = h0 - h1. From the third, r q2^c = h0 - h2. Divide: (q2/q1)^c = (h0 - h2)/(h0 - h1). Since h0 - h2 = (h0 - h1) + (h1 - h2), the ratio is 1 + (h1 - h2)/(h0 - h1) and c = ln(1 + (h1 - h2)/(h0 - h1)) / ln(q2/q1). With q2/q1 = 1 + (q2 - q1)/q1 this is the code form with `ln_1p`. Then r = (h0 - h1)/q1^c. Range: 0 < q1 < q2 and h0 > h1 > h2 >= 0 (so both logarithms are defined and c > 0). Errors: `InvalidInput`, `NoValue`.

## pump_gain

Derivation. Affinity rule. At a constant pump shape and a negligible effect of viscosity, dimensional analysis gives q proportional to the speed ratio s and head h proportional to s^2, so h(q, s) = s^2 H(q/s) with the curve at full speed H(x) = h0 - r x^c. Then h = s^2 h0 - s^2 r (q/s)^c = s^2 h0 - r s^(2-c) q^c, which is the code (`u` = s^(2-c), `t q` = q^c). Slope by the chain rule: dh/dq = -s^2 r c (q/s)^(c-1) (1/s) = -c r s^(2-c) q^(c-1), the code value `-(c r u t)`. Range: h0 > 0, r >= 0, c > 0, s > 0, q >= 0 (all finite). `NoValue` when a result is not finite (the slope at q = 0 when c < 1).

## pump_flow_at_head

Derivation. Start from the curve of `pump_gain`: H = s^2 h0 - r s^(2-c) q^c. Then q^c = (s^2 h0 - H)/(r s^(2-c)); with d = s^2 h0 - H, q = (d/(r s^(2-c)))^(1/c). Differentiate q^c with respect to H: c q^(c-1) dq/dH = -1/(r s^(2-c)), so dq/dH = -q/(c d), using q^c = d/(r s^(2-c)). The code does the same: it returns `NoValue` when d <= 0 (head at or above shutoff). Range: h0 > 0, r > 0, c > 0, s > 0, head >= 0.

## pump_curve_three_points_u

Each measured coordinate enters the original three-point fit. The shutoff flow is constrained to zero and must have zero standard deviation. The nominal native result is retained; numeric_slope evaluates independent first-order propagation in f64, accepting a slope only when both sides and two widths agree. No result is returned for an uncertain coordinate with no finite slope. The three returned standard deviations do not represent correlations between fitted coefficients; pass the original measured points to caller Monte Carlo when those correlations are required.

Precision: propagation is evaluated in f64 and rounded once for f32. Nominal values are retained bit for bit. A non-finite standard deviation is an error.

Validation: `tests/uncertain_rest_2.rs` checks native bits, analytic derivatives or fixed-seed Monte Carlo with 4000 samples and a five percent bound, and invalid domains.
