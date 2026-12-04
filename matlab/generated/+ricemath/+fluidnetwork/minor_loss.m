function [result, err] = minor_loss(q, diameter, k)
% MINOR_LOSS C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.minor_loss(q, diameter, k)
% Input q: m^3/s.
% Input diameter: m.
% Input k: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('minor_loss', {q, diameter, k});
else
    result = ricemath_fluidnetwork_call('minor_loss', {q, diameter, k});
end
end
