% Copyright (c) 2026 Kevin J. Rice
%!test
%! % Given an invalid diameter, when two outputs are requested, then C detail is returned.
%! [result, err] = ricemath.fluidnetwork.reynolds(1, -1, 1);
%! assert(isempty(result));
%! assert(err.status, 513);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'diameter');
%! assert(err.reason, 'must be finite and greater than 0');
%! assert(err.message, 'invalid input diameter: must be finite and greater than 0');
