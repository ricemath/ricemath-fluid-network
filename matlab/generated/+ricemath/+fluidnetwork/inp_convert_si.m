function [result, err] = inp_convert_si(units, tables)
% INP_CONVERT_SI C library call on text or tables, in the units of the file.
% Usage: result = ricemath.fluidnetwork.inp_convert_si(units, tables)
% Output: tables with junctions N-by-2, reservoirs N-by-1, tanks N-by-5 and pipes N-by-7, converted to SI.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err. Single inputs give single numbers.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('inp_convert_si', {units, tables}, true);
else
    result = ricemath_fluidnetwork_call('inp_convert_si', {units, tables}, true);
end
end
