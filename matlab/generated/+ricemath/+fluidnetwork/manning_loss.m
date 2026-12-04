function [result, err] = manning_loss(q, length, diameter, n)
% MANNING_LOSS C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.manning_loss(q, length, diameter, n)
% Input q: m^3/s.
% Input length: m.
% Input diameter: m.
% Input n: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('manning_loss', {q, length, diameter, n});
else
    result = ricemath_fluidnetwork_call('manning_loss', {q, length, diameter, n});
end
end
