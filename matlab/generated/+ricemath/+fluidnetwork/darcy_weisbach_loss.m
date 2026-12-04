function result = darcy_weisbach_loss(q, length, diameter, roughness, viscosity)
% DARCY_WEISBACH_LOSS C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.darcy_weisbach_loss(q, length, diameter, roughness, viscosity)
% Input q: m^3/s.
% Input length: m.
% Input diameter: m.
% Input roughness: m.
% Input viscosity: m^2/s.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('darcy_weisbach_loss', {q, length, diameter, roughness, viscosity});
end
