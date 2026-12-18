function [result, err] = pipe_travel_time(length, diameter, flow)
% PIPE_TRAVEL_TIME C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.pipe_travel_time(length, diameter, flow)
% Input length: m.
% Input diameter: m.
% Input flow: m^3/s.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('pipe_travel_time', {length, diameter, flow});
else
    result = ricemath_fluidnetwork_call('pipe_travel_time', {length, diameter, flow});
end
end
