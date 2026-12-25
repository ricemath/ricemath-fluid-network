function [result, err] = inp_pattern_read(text, id)
% INP_PATTERN_READ C library call on text or tables, in the units of the file.
% Usage: result = ricemath.fluidnetwork.inp_pattern_read(text, id)
% Output: column of multipliers.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err. Single inputs give single numbers.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('inp_pattern_read', {text, id}, true);
else
    result = ricemath_fluidnetwork_call('inp_pattern_read', {text, id}, true);
end
end
