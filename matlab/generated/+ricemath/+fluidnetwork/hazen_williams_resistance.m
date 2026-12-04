function result = hazen_williams_resistance(length, diameter, c)
% HAZEN_WILLIAMS_RESISTANCE C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.hazen_williams_resistance(length, diameter, c)
% Input length: m.
% Input diameter: m.
% Input c: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('hazen_williams_resistance', {length, diameter, c});
end
