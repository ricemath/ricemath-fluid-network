# Methods: darcy

## reynolds

Re = (|q| / A) d / nu, with A = pi d^2 / 4. Units: q in m^3/s, d in m, nu in m^2/s; Re has no unit. Steps: validate (q finite, d and nu finite and > 0), compute A, then Re. Errors: `InvalidInput` for a bad value, `NoValue` when the result is not finite. This is the definition of the Reynolds number for a full circular pipe.

## darcy_friction_factor

Darcy friction factor f from Re and relative roughness e/d. Steps: f = 64/Re for Re <= 2000; Swamee-Jain f = 0.25 / log10(e/(3.7 d) + 5.74/Re^0.9)^2 for Re >= 4000; between 2000 and 4000 a cubic Hermite transition joins the two (defined in the module documentation). Range: Re finite and > 0, relative roughness finite and >= 0. The Swamee-Jain formula is published in Swamee and Jain (1976). Nobody here read that paper, so the function is in the gap list.

## darcy_weisbach_loss

Derivation. Definition of the factor f: h = f (L/d) v^2/(2 g), with v = q/A, A = pi d^2/4, w = L/d. Laminar part. For steady flow in a round pipe of radius R the momentum balance is mu (1/r)(r u')' = -dp/dx = G. Integrate twice with u finite at r = 0 and u(R) = 0: u(r) = G (R^2 - r^2)/(4 mu). The flow is q = integral of u 2 pi r dr from 0 to R = pi G R^4/(8 mu). With G = rho g h/L and mu = rho nu: h = 8 nu L q/(g pi R^4); with R = d/2 this is h = 128 nu L q/(g pi d^4). The code keeps this for Re <= 2000: the slope g = 32 nu w/(gravity d A) equals 128 nu L/(g pi d^4), and h = g q. Putting v = 4q/(pi d^2) and Re = |v| d/nu into the definition of f gives f = 64/Re, so the two forms agree. Turbulent part. h = f w v|v|/(2 g) with f and df/dRe from `friction` (the function of `darcy_friction_factor` and its own entry). Because Re = |v| d/nu is proportional to |q|, dRe/dq = Re sgn(q)/|q|. The product rule on f(Re) v|v|: d(v|v|)/dq = 2|v|/A, and the term with df/dRe is v|v| (df/dRe) dRe/dq = |v| Re (df/dRe) / A. So dh/dq = w |v| (2 f + Re df/dRe) / (2 g A), which is the code line. Units: q in m^3/s, lengths in m, nu in m^2/s, head in m. Range: L, d, nu > 0; roughness >= 0 in m; q finite. The Darcy form is the definition of f; the laminar law is derived above.

## colebrook_friction_factor

Solves the Colebrook-White equation for f and gives [f, df/dRe]. With y = 1/sqrt(f): y + a ln(A + B y) = 0, A = rel/3.7, B = 2.51/Re, a = 2/ln 10. Steps: start from Swamee-Jain, then Newton iteration on y with a stop rule in the code; the slope is -2 a B / (y^2 Re (A + B y + a B)). Range: Re >= 4000, relative roughness in [0, 1]. The equation is published in Colebrook (1939); not read here; gap.

## churchill_friction_factor

f = 8 ((8/Re)^12 + (A+B)^(-3/2))^(1/12), A = a^16, B = b^16, a = 2.457 ln(1/((7/Re)^0.9 + 0.27 rel)), b = 37530/Re. Powers of sixteen and the final sum use logarithmic scaling. The formula is published in Churchill (1977); not read here; gap.

## haaland_friction_factor

t = -1.8 log10((rel/3.7)^1.11 + 6.9/Re), f = 1/t^2 for t > 0. This is Lienhard and Lienhard (2024), Eq. (7.50), p. 373, written as f = 1/(1.8 log10(6.9/Re + ((e/D)/3.7)^1.11))^2; the book gives it for e/D from 0 to 0.05 and Re from 4000 to 10^8 (the place was read by the planner, 2026-12-26). The code agrees in form and constants. `NoValue` for t <= 0 or a result that is not finite. Range of the code: Re finite > 0, rel in [0, 1]; the code does not enforce the narrower range of the book. The function returns f only. For the slope, with u = (rel/3.7)^1.11 + 6.9/Re and t = -1.8 log10 u: du/dRe = -6.9/Re^2, dt/dRe = 1.8 (6.9/Re^2)/(u ln 10), and df/dRe = -2 t^-3 dt/dRe = -2 f (dt/dRe)/t. The original paper is Haaland (1983), not read.
