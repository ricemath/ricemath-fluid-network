function [result, err] = flow_unit_factor(units)
% FLOW_UNIT_FACTOR C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.flow_unit_factor(units)
% Input units: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('flow_unit_factor', {units});
else
    result = ricemath_fluidnetwork_call('flow_unit_factor', {units});
end
end
