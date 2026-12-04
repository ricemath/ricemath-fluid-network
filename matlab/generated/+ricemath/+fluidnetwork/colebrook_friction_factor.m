function result = colebrook_friction_factor(re, rel_roughness)
% COLEBROOK_FRICTION_FACTOR C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.colebrook_friction_factor(re, rel_roughness)
% Input re: C header value; SI where dimensional.
% Input rel_roughness: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('colebrook_friction_factor', {re, rel_roughness});
end
