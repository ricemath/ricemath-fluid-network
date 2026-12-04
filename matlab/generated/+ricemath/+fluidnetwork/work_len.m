function [result, err] = work_len(junctions, pipes)
% WORK_LEN C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.work_len(junctions, pipes)
% Input junctions: C header value; SI where dimensional.
% Input pipes: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('work_len', {junctions, pipes});
else
    result = ricemath_fluidnetwork_call('work_len', {junctions, pipes});
end
end
