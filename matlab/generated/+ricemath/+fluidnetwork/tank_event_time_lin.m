function [result, err] = tank_event_time_lin(tank, level, target, inflow)
% TANK_EVENT_TIME_LIN C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.tank_event_time_lin(tank, level, target, inflow)
% Input tank: C header value; SI where dimensional.
% Input level: m.
% Input target: C header value; SI where dimensional.
% Input inflow: m^3/s.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if ~isstruct(tank) || ~isscalar(tank) || ~all(isfield(tank, {'elevation', 'init_level', 'min_level', 'max_level', 'diameter'}))
    error('ricemath:fluidnetwork:invalid_input', 'Invalid tank shape or fields.');
end
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('tank_event_time_lin', {tank.elevation, tank.init_level, tank.min_level, tank.max_level, tank.diameter, level, target, inflow});
else
    result = ricemath_fluidnetwork_call('tank_event_time_lin', {tank.elevation, tank.init_level, tank.min_level, tank.max_level, tank.diameter, level, target, inflow});
end
end
