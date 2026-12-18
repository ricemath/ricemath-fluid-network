function [result, err] = pipe_step_outlet_lag(c_old, c_new, k, travel_time, time)
% PIPE_STEP_OUTLET_LAG C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.pipe_step_outlet_lag(c_old, c_new, k, travel_time, time)
% Input c_old: C header value; SI where dimensional.
% Input c_new: C header value; SI where dimensional.
% Input k: C header value; SI where dimensional.
% Input travel_time: C header value; SI where dimensional.
% Input time: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('pipe_step_outlet_lag', {c_old, c_new, k, travel_time, time});
else
    result = ricemath_fluidnetwork_call('pipe_step_outlet_lag', {c_old, c_new, k, travel_time, time});
end
end
