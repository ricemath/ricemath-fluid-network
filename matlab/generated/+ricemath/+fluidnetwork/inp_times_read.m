function [result, err] = inp_times_read(text)
% INP_TIMES_READ C library call on text or tables, in the units of the file.
% Usage: result = ricemath.fluidnetwork.inp_times_read(text)
% Output: result.duration, hydraulic_step, pattern_step in s.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err. Single inputs give single numbers.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('inp_times_read', {text}, true);
else
    result = ricemath_fluidnetwork_call('inp_times_read', {text}, true);
end
end
