function [result, err] = inp_pump_read(text, index)
% INP_PUMP_READ C library call on text or tables, in the units of the file.
% Usage: result = ricemath.fluidnetwork.inp_pump_read(text, index)
% Output: struct; found is 0 when the pump is absent.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err. Single inputs give single numbers.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('inp_pump_read', {text, index}, true);
else
    result = ricemath_fluidnetwork_call('inp_pump_read', {text, index}, true);
end
end
