function result = emitter_flow(coefficient, exponent, pressure)
% EMITTER_FLOW C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.emitter_flow(coefficient, exponent, pressure)
% Input coefficient: C header value; SI where dimensional.
% Input exponent: C header value; SI where dimensional.
% Input pressure: m.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('emitter_flow', {coefficient, exponent, pressure});
end
