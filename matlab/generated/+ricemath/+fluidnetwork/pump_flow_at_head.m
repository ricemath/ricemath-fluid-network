function [result, err] = pump_flow_at_head(curve, speed, head)
% PUMP_FLOW_AT_HEAD C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.pump_flow_at_head(curve, speed, head)
% Input curve: C header value; SI where dimensional.
% Input speed: C header value; SI where dimensional.
% Input head: m.
% Output: C out entries in the last dimension; input shape retained.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err, with the set detail fields.
% Copyright (c) 2026 Kevin J. Rice
if ~isnumeric(curve) || ~isreal(curve) || ~(isvector(curve) && numel(curve) == 3)
    error('ricemath:fluidnetwork:invalid_input', 'Invalid curve shape or fields.');
end
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('pump_flow_at_head', {curve(1), curve(2), curve(3), speed, head});
else
    result = ricemath_fluidnetwork_call('pump_flow_at_head', {curve(1), curve(2), curve(3), speed, head});
end
end
