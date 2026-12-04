function test_errors()
    % TEST_ERRORS Check both output forms for fixture error kinds and detail fields.
    % Copyright (c) 2026 Kevin J. Rice
    test_replay(true);
end

%!test
%! % Given fixture errors, when called in both forms, then status and details agree.
%! test_errors();

%!test
%! % Given invalid diameter, when two outputs are requested, then detail is returned.
%! [result, err] = ricemath.fluidnetwork.reynolds(1, -1, 1);
%! assert(isempty(result));
%! assert(err.status, 513);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'diameter');
%! assert(err.position, 1);
%! assert(err.message, 'invalid input diameter: must be finite and greater than 0');
%! assert(~isfield(err, 'expected'));
%! [result, err] = ricemath.fluidnetwork.reynolds(1, 1, 1);
%! assert(~isempty(result)); assert(isempty(err));
%! [result, err] = ricemath.fluidnetwork.version();
%! assert(ischar(result)); assert(isempty(err));

%!test
%! % Given short buffers, when returned as detail, then only set numbers are present.
%! net = struct('junctions', [0, 1], 'fixed', 10, 'pipes', [1, 0, 1, 1, 1, 0, 1]);
%! [result, err] = ricemath.fluidnetwork.check_slices(net, [], 0, 0);
%! assert(isempty(result)); assert(err.field, 'work');
%! assert(~isfield(err, 'expected')); assert(~isfield(err, 'found'));
%! assert(~isfield(err, 'index'));
%! caught = false;
%! try
%!     ricemath.fluidnetwork.check_slices(net, [], 0, 0);
%! catch thrown
%!     caught = true;
%!     assert(thrown.message, err.message);
%! end
%! assert(caught);

%!test
%! % Given a failed pivot, when either form is called, then the index and wording agree.
%! [result, err] = ricemath.fluidnetwork.ldlt_solve(0, 1);
%! assert(isempty(result)); assert(err.kind_name, 'singular');
%! assert(err.index, 0); assert(err.set, 4);
%! assert(err.message, 'singular: junction 0 has no path to a fixed-head node');
%! assert(~isfield(err, 'found'));
%! caught = false;
%! try
%!     ricemath.fluidnetwork.ldlt_solve(0, 1);
%! catch thrown
%!     caught = true; assert(thrown.message, err.message);
%! end
%! assert(caught);

%!test
%! % Given one allowed iteration, when solving, then convergence detail has the count.
%! net = struct('junctions', [0, 1], 'fixed', 10, 'pipes', [1, 0, 1, 1, 1, 0, 1]);
%! options = struct('tolerance', 1e-8, 'max_iterations', 1);
%! [result, err] = ricemath.fluidnetwork.gga_solve(net, @(k, q) deal(q, 1), options);
%! assert(isempty(result)); assert(err.kind_name, 'no_convergence');
%! assert(err.found, 1); assert(err.set, 2);
%! assert(err.message, 'no convergence after 1 iterations');
%! assert(~isfield(err, 'index'));
