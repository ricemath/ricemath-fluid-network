function [result, err] = inp_valve_read(text, index)
% INP_VALVE_READ C library call on text or tables, in the units of the file.
% Usage: result = ricemath.fluidnetwork.inp_valve_read(text, index)
% Output: struct; kind 0 PRV, 1 PSV, 2 PBV, 3 FCV, 4 TCV, 5 GPV.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err. Single inputs give single numbers.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('inp_valve_read', {text, index}, true);
else
    result = ricemath_fluidnetwork_call('inp_valve_read', {text, index}, true);
end
end
