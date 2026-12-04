function result = pump_curve_one_point(flow, head)
% PUMP_CURVE_ONE_POINT C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.pump_curve_one_point(flow, head)
% Input flow: m^3/s.
% Input head: m.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('pump_curve_one_point', {flow, head});
end
