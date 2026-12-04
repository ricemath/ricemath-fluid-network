function result = pipe_loss(law, pipe, q)
% PIPE_LOSS C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.pipe_loss(law, pipe, q)
% Input law: C header value; SI where dimensional.
% Input pipe: C header value; SI where dimensional.
% Input q: m^3/s.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('pipe_loss', {law.kind, law.viscosity, pipe.start, pipe.end, pipe.length, pipe.diameter, pipe.roughness, pipe.minor_loss, pipe.open, q});
end
