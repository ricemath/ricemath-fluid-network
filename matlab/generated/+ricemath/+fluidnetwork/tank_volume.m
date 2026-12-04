function result = tank_volume(tank, level)
% TANK_VOLUME C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.tank_volume(tank, level)
% Input tank: C header value; SI where dimensional.
% Input level: m.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('tank_volume', {tank.elevation, tank.init_level, tank.min_level, tank.max_level, tank.diameter, level});
end
