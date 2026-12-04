function result = pump_curve_three_points(points)
% PUMP_CURVE_THREE_POINTS C library hydraulic calculation.
% Usage: result = ricemath.fluidnetwork.pump_curve_three_points(points)
% Input points: C header value; SI where dimensional.
% Output: C out entries in the last dimension; input shape retained.
% Errors: ricemath:fluidnetwork:<C kind name> with C detail.
% Copyright (c) 2026 Kevin J. Rice
if ~isnumeric(points) || ~isreal(points) || ~(isequal(size(points), [3, 2]))
    error('ricemath:fluidnetwork:invalid_input', 'Invalid points shape or fields.');
end
result = ricemath_fluidnetwork_call('pump_curve_three_points', {points(1, 1), points(1, 2), points(2, 1), points(2, 2), points(3, 1), points(3, 2)});
end
