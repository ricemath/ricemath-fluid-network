function [result, err] = pipe_loss(law, pipe, q)
% PIPE_LOSS C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.pipe_loss(law, pipe, q)
% Input law: C header value; SI where dimensional.
% Input pipe: C header value; SI where dimensional.
% Input q: m^3/s.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if ~isstruct(law) || ~isscalar(law) || ~all(isfield(law, {'kind', 'viscosity'}))
    error('ricemath:fluidnetwork:invalid_input', 'Invalid law shape or fields.');
end
if ~isstruct(pipe) || ~isscalar(pipe) || ~all(isfield(pipe, {'start', 'end', 'length', 'diameter', 'roughness', 'minor_loss', 'open'}))
    error('ricemath:fluidnetwork:invalid_input', 'Invalid pipe shape or fields.');
end
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('pipe_loss', {law.kind, law.viscosity, pipe.start, pipe.end, pipe.length, pipe.diameter, pipe.roughness, pipe.minor_loss, pipe.open, q});
else
    result = ricemath_fluidnetwork_call('pipe_loss', {law.kind, law.viscosity, pipe.start, pipe.end, pipe.length, pipe.diameter, pipe.roughness, pipe.minor_loss, pipe.open, q});
end
end
