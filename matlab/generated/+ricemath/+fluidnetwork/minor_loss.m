function result = minor_loss(q, diameter, k)
% MINOR_LOSS C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.minor_loss(q, diameter, k)
% Input q: m^3/s.
% Input diameter: m.
% Input k: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('minor_loss', {q, diameter, k});
end
