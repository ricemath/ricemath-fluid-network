function [result, err] = bulk_decay(c0, k, time)
% BULK_DECAY C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.bulk_decay(c0, k, time)
% Input c0: C header value; SI where dimensional.
% Input k: C header value; SI where dimensional.
% Input time: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('bulk_decay', {c0, k, time});
else
    result = ricemath_fluidnetwork_call('bulk_decay', {c0, k, time});
end
end
