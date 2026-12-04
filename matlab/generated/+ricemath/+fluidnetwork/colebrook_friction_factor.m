function [result, err] = colebrook_friction_factor(re, rel_roughness)
% COLEBROOK_FRICTION_FACTOR C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.colebrook_friction_factor(re, rel_roughness)
% Input re: C header value; SI where dimensional.
% Input rel_roughness: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('colebrook_friction_factor', {re, rel_roughness});
else
    result = ricemath_fluidnetwork_call('colebrook_friction_factor', {re, rel_roughness});
end
end
