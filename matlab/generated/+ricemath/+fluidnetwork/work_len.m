function result = work_len(junctions, pipes)
% WORK_LEN C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.work_len(junctions, pipes)
% Input junctions: C header value; SI where dimensional.
% Input pipes: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('work_len', {junctions, pipes});
end
