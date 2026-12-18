function [result, err] = tank_lifo_outflow(volumes, concs, out_volume)
% TANK_LIFO_OUTFLOW Slice/buffer call in SI units; real vectors or N-by-field matrices.
% Network: junctions [elevation demand], fixed [head], pipes in C field order.
% Node and callback indices are zero based. Loss returns two real scalars [h, slope].
% Buffers: columns in result.a/b or result.heads/flows; stats: iterations/change.
% Errors: one output throws ricemath:fluidnetwork:<C kind>.
% Two outputs return [] and err. Callback errors keep their identifier.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_fluidnetwork_call('tank_lifo_outflow', {volumes, concs, out_volume}, true);
else
    result = ricemath_fluidnetwork_call('tank_lifo_outflow', {volumes, concs, out_volume}, true);
end
end
