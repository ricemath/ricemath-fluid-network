function [result, err] = tank_cmix_step(volume, conc, c_in, inflow, outflow, dt)
% TANK_CMIX_STEP C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.tank_cmix_step(volume, conc, c_in, inflow, outflow, dt)
% Input volume: C header value; SI where dimensional.
% Input conc: C header value; SI where dimensional.
% Input c_in: C header value; SI where dimensional.
% Input inflow: m^3/s.
% Input outflow: C header value; SI where dimensional.
% Input dt: s.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('tank_cmix_step', {volume, conc, c_in, inflow, outflow, dt});
else
    result = ricemath_fluidnetwork_call('tank_cmix_step', {volume, conc, c_in, inflow, outflow, dt});
end
end
