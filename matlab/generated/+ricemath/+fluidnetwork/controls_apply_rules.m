function [result, err] = controls_apply_rules(elevations, fixed, simple, rules, heads, time, links)
% CONTROLS_APPLY_RULES C library call on text or tables, in the units of the file.
% Usage: result = ricemath.fluidnetwork.controls_apply_rules(elevations, fixed, simple, rules, heads, time, links)
% Output: result.changed flag and result.next; links is not changed.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err. Single inputs give single numbers.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('controls_apply_rules', {elevations, fixed, simple, rules, heads, time, links}, true);
else
    result = ricemath_fluidnetwork_call('controls_apply_rules', {elevations, fixed, simple, rules, heads, time, links}, true);
end
end
