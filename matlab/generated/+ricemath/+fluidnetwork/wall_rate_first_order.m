function [result, err] = wall_rate_first_order(kw, kf, radius)
% WALL_RATE_FIRST_ORDER C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.wall_rate_first_order(kw, kf, radius)
% Input kw: C header value; SI where dimensional.
% Input kf: C header value; SI where dimensional.
% Input radius: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('wall_rate_first_order', {kw, kf, radius});
else
    result = ricemath_fluidnetwork_call('wall_rate_first_order', {kw, kf, radius});
end
end
