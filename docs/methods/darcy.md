# Methods: darcy

## reynolds

Re = (|q| / A) d / nu, with A = pi d^2 / 4. Units: q in m^3/s, d in m, nu in m^2/s; Re has no unit. Steps: validate (q finite, d and nu finite and > 0), compute A, then Re. Errors: `InvalidInput` for a bad value, `NoValue` when the result is not finite. This is the definition of the Reynolds number for a full circular pipe.

## darcy_friction_factor

Darcy friction factor f from Re and relative roughness e/d. Steps: f = 64/Re for Re <= 2000; Swamee-Jain f = 0.25 / log10(e/(3.7 d) + 5.74/Re^0.9)^2 for Re >= 4000; between 2000 and 4000 a cubic Hermite transition joins the two (defined in the module documentation). Range: Re finite and > 0, relative roughness finite and >= 0. The Swamee-Jain formula is published in Swamee and Jain (1976). Nobody here read that paper, so the function is in the gap list.

## darcy_weisbach_loss

Head loss h (m) and slope dh/dq in SI units. Through Re 2000: h = 128 nu L q / (g pi d^4). Above: h = f (L/d) v|v|/(2g) with v = q/A, and dh/dq = (L/d)|v|(2f + Re df/dRe)/(2 g A), f from `darcy_friction_factor` (with the Colebrook-White slope in the turbulent range as the code states). Range: L, d, nu > 0; roughness >= 0 in m. The Darcy-Weisbach form is a textbook formula that nobody here read from a source; gap.

## colebrook_friction_factor

Solves the Colebrook-White equation for f and gives [f, df/dRe]. With y = 1/sqrt(f): y + a ln(A + B y) = 0, A = rel/3.7, B = 2.51/Re, a = 2/ln 10. Steps: start from Swamee-Jain, then Newton iteration on y with a stop rule in the code; the slope is -2 a B / (y^2 Re (A + B y + a B)). Range: Re >= 4000, relative roughness in [0, 1]. The equation is published in Colebrook (1939); not read here; gap.

## churchill_friction_factor

f = 8 ((8/Re)^12 + (A+B)^(-3/2))^(1/12), A = a^16, B = b^16, a = 2.457 ln(1/((7/Re)^0.9 + 0.27 rel)), b = 37530/Re. Powers of sixteen and the final sum use logarithmic scaling. The formula is published in Churchill (1977); not read here; gap.

## haaland_friction_factor

t = -1.8 log10((rel/3.7)^1.11 + 6.9/Re), f = 1/t^2 for t > 0. `NoValue` for t <= 0 or a result that is not finite. Range: Re finite > 0, rel in [0, 1]. The formula is published in Haaland (1983); not read here; gap.
