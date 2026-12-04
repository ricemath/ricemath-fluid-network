function result = pressure_demand(required, p_min, p_required, pressure, exponent)
% PRESSURE_DEMAND C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.pressure_demand(required, p_min, p_required, pressure, exponent)
% Input required: m^3/s.
% Input p_min: m.
% Input p_required: m.
% Input pressure: m.
% Input exponent: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('pressure_demand', {required, p_min, p_required, pressure, exponent});
end
