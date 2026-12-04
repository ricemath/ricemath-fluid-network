function result = manning_loss(q, length, diameter, n)
% MANNING_LOSS C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.manning_loss(q, length, diameter, n)
% Input q: m^3/s.
% Input length: m.
% Input diameter: m.
% Input n: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('manning_loss', {q, length, diameter, n});
end
