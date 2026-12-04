function [result, err] = reynolds(q, diameter, viscosity)
% REYNOLDS C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.reynolds(q, diameter, viscosity)
% Input q: m^3/s.
% Input diameter: m.
% Input viscosity: m^2/s.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('reynolds', {q, diameter, viscosity});
else
    result = ricemath_fluidnetwork_call('reynolds', {q, diameter, viscosity});
end
end
