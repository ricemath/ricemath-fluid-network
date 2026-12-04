function result = flow_unit_factor(units)
% FLOW_UNIT_FACTOR C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.flow_unit_factor(units)
% Input units: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('flow_unit_factor', {units});
end
