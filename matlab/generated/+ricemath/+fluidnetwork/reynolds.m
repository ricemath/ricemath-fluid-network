function result = reynolds(q, diameter, viscosity)
% REYNOLDS C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.reynolds(q, diameter, viscosity)
% Input q: m^3/s.
% Input diameter: m.
% Input viscosity: m^2/s.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('reynolds', {q, diameter, viscosity});
end
