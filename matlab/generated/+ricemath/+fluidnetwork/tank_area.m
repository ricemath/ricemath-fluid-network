function result = tank_area(tank)
% TANK_AREA C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.tank_area(tank)
% Input tank: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
if ~isstruct(tank) || ~isscalar(tank) || ~all(isfield(tank, {'elevation', 'init_level', 'min_level', 'max_level', 'diameter'}))
    error('ricemath:fluidnetwork:invalid_input', 'Invalid tank shape or fields.');
end
result = ricemath_fluidnetwork_call('tank_area', {tank.elevation, tank.init_level, tank.min_level, tank.max_level, tank.diameter});
end
