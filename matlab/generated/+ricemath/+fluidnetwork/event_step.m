function [result, err] = event_step(dt, event, has_event)
% EVENT_STEP C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.event_step(dt, event, has_event)
% Input dt: s.
% Input event: C header value; SI where dimensional.
% Input has_event: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('event_step', {dt, event, has_event});
else
    result = ricemath_fluidnetwork_call('event_step', {dt, event, has_event});
end
end
