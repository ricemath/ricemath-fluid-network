function [result, err] = hazen_williams_loss_rhw(q, length, diameter, c)
% HAZEN_WILLIAMS_LOSS_RHW C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.hazen_williams_loss_rhw(q, length, diameter, c)
% Input q: m^3/s.
% Input length: m.
% Input diameter: m.
% Input c: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('hazen_williams_loss_rhw', {q, length, diameter, c});
else
    result = ricemath_fluidnetwork_call('hazen_williams_loss_rhw', {q, length, diameter, c});
end
end
