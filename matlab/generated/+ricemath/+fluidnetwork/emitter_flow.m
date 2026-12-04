function [result, err] = emitter_flow(coefficient, exponent, pressure)
% EMITTER_FLOW C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.emitter_flow(coefficient, exponent, pressure)
% Input coefficient: C header value; SI where dimensional.
% Input exponent: C header value; SI where dimensional.
% Input pressure: m.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('emitter_flow', {coefficient, exponent, pressure});
else
    result = ricemath_fluidnetwork_call('emitter_flow', {coefficient, exponent, pressure});
end
end
