function [result, err] = pump_curve_one_point(flow, head)
% PUMP_CURVE_ONE_POINT C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.pump_curve_one_point(flow, head)
% Input flow: m^3/s.
% Input head: m.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('pump_curve_one_point', {flow, head});
else
    result = ricemath_fluidnetwork_call('pump_curve_one_point', {flow, head});
end
end
