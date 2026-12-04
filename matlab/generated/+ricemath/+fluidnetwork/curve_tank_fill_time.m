function result = curve_tank_fill_time(curve, level, inflow)
% CURVE_TANK_FILL_TIME Slice/buffer call in SI units; real vectors or N-by-field matrices.
% Network: junctions [elevation demand], fixed [head], pipes in C field order.
% Node and callback indices are zero based. Loss returns two real scalars [h, slope].
% Buffers: columns in result.a/b or result.heads/flows; stats: iterations/change.
% Errors: ricemath:fluidnetwork:<C kind>; callback errors retain their identifier.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_call('curve_tank_fill_time', {curve, level, inflow}, true);
end
