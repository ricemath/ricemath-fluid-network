function result = hazen_williams_loss(q, length, diameter, c)
% HAZEN_WILLIAMS_LOSS C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.hazen_williams_loss(q, length, diameter, c)
% Input q: m^3/s.
% Input length: m.
% Input diameter: m.
% Input c: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('hazen_williams_loss', {q, length, diameter, c});
end
