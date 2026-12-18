function [result, err] = darcy_weisbach_loss_cw(q, length, diameter, roughness, viscosity)
% DARCY_WEISBACH_LOSS_CW C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.darcy_weisbach_loss_cw(q, length, diameter, roughness, viscosity)
% Input q: m^3/s.
% Input length: m.
% Input diameter: m.
% Input roughness: m.
% Input viscosity: m^2/s.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('darcy_weisbach_loss_cw', {q, length, diameter, roughness, viscosity});
else
    result = ricemath_fluidnetwork_call('darcy_weisbach_loss_cw', {q, length, diameter, roughness, viscosity});
end
end
