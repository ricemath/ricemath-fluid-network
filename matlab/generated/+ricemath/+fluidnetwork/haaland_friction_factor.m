function result = haaland_friction_factor(re, rel_roughness)
% HAALAND_FRICTION_FACTOR C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.haaland_friction_factor(re, rel_roughness)
% Input re: C header value; SI where dimensional.
% Input rel_roughness: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('haaland_friction_factor', {re, rel_roughness});
end
