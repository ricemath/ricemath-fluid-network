function result = version()
% VERSION C library version string.
% Usage: result = ricemath.fluidnetwork.version()
% Output: version text.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidnetwork_mex('version');
end
