function test_shapes()
    % TEST_SHAPES Slice, buffer, and callback contracts.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given simple inputs, when each wrapper runs, then native Rust bits agree.
%! % Expected bits recorded from one native Rust run of these eight functions.
%! curve = [0, 0; 2, 8];
%! names = {'pattern_factor', 'curve_tank_volume', 'curve_tank_level', ...
%!          'curve_tank_fill_time', 'curve_tank_step'};
%! args = {{[2, 4], 1, 1}, {curve, 1}, {curve, 4}, {curve, 1, 2}, {curve, 1, 2, 1}};
%! bits = {'4010000000000000', '4010000000000000', '3ff0000000000000', ...
%!         '4000000000000000', '3ff8000000000000'};
%! for index = 1:numel(names)
%!     for narrow = [false, true]
%!         input = args{index};
%!         if narrow, input = cellfun(@single, input, 'UniformOutput', false); end
%!         value = feval(['ricemath.fluidnetwork.', names{index}], input{:});
%!         assert(typecast(double(value), 'uint64'), typecast(hex2num(bits{index}), 'uint64'));
%!     end
%! end
%! result = ricemath.fluidnetwork.ldlt_solve([4, 2, 2, 3], [6, 5]);
%! assert(typecast(result.a, 'uint64'), typecast([4; 2; 0.5; 2], 'uint64'));
%! assert(typecast(result.b, 'uint64'), typecast([1; 1], 'uint64'));
%! net = struct('junctions', [0, 1], 'fixed', 10, 'pipes', [1, 0, 1, 1, 1, 0, 1]);
%! assert(isempty(ricemath.fluidnetwork.check_slices(net, zeros(4, 1), 0, 0)));
%! result = ricemath.fluidnetwork.gga_solve(net, @(k, q) deal(q, 1), ...
%!          struct('tolerance', 1e-8, 'max_iterations', 100));
%! assert(result.heads, 9); assert(result.flows, 1);
%! assert(size(result.heads), [1, 1]); assert(result.iterations, 3); assert(result.change, 0);
%! net.junctions = single(net.junctions);
%! result = ricemath.fluidnetwork.gga_solve(net, @(k, q) deal(q, 1), ...
%!          struct('tolerance', 1e-8, 'max_iterations', 100));
%! assert(isa(result.heads, 'single')); assert(result.heads, single(9));
%! result = ricemath.fluidnetwork.ldlt_solve(single([4, 2, 2, 3]), [6, 5]);
%! assert(isa(result.b, 'single')); assert(result.b, single([1; 1]));

%!test
%! % Given invalid lengths, when called, then the C input identifier is retained.
%! calls = {@() ricemath.fluidnetwork.ldlt_solve([], 1), ...
%!          @() ricemath.fluidnetwork.curve_tank_volume([0, 1, 2], 1), ...
%!          @() ricemath.fluidnetwork.pattern_factor([], 1, 0), ...
%!          @() ricemath.fluidnetwork.pattern_factor(ones(2), 1, 0), ...
%!          @() ricemath.fluidnetwork.pattern_factor(1i, 1, 0), ...
%!          @() ricemath.fluidnetwork.pattern_factor(sparse(1), 1, 0)};
%! for index = 1:numel(calls)
%!     caught = false;
%!     try, calls{index}(); catch err
%!         caught = true; assert(err.identifier, 'ricemath:fluidnetwork:invalid_input');
%!     end
%!     assert(caught);
%! end
%! result = ricemath.fluidnetwork.ldlt_solve([], []);
%! assert(size(result.b), [0, 1]);

%!test
%! % Given callback failures, when MEX returns, then the original identifier survives.
%! net = struct('junctions', [0, 1], 'fixed', 10, 'pipes', [1, 0, 1, 1, 1, 0, 1]);
%! options = struct('tolerance', 1e-8, 'max_iterations', 100);
%! callbacks = {@(k, q) error('caller:failure', 'original'), ...
%!              @(k, q) deal([q, q], 1), @(k, q) deal(q, 1i), ...
%!              @(k, q) deal([], 1), @(k, q) deal('a', 1)};
%! ids = {'caller:failure', 'ricemath:fluidnetwork:callback', ...
%!        'ricemath:fluidnetwork:callback', 'ricemath:fluidnetwork:callback', ...
%!        'ricemath:fluidnetwork:callback'};
%! for narrow = [false, true]
%!     if narrow, net.junctions = single(net.junctions); end
%!     for index = 1:numel(callbacks)
%!         caught = false;
%!         try, ricemath.fluidnetwork.gga_solve(net, callbacks{index}, options); catch err
%!             caught = true; assert(err.identifier, ids{index});
%!             if index == 1, assert(err.message, 'original'); end
%!         end
%!         assert(caught);
%!     end
%! end
%! result = ricemath.fluidnetwork.gga_solve(net, @(k, q) deal(q, 1), options);
%! assert(result.heads, single(9));

%!test
%! % Given the current C catalogue, when listed, then only unbound forms are skipped.
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! assert(sort(strsplit(strtrim(text))), {'eps_run', 'inp_counts', 'inp_read'});

%!test
%! % Given empty slices or extra capacity, when valid, then column outputs are retained.
%! for narrow = [false, true]
%!     values = [4, 2, 2, 3, 99]; rhs = [6, 5];
%!     if narrow, values = single(values); rhs = single(rhs); end
%!     result = ricemath.fluidnetwork.ldlt_solve(values, rhs);
%!     assert(result.a, cast([4; 2; 0.5; 2; 99], class(values)));
%!     assert(result.b, cast([1; 1], class(values)));
%!     assert(values(end), cast(99, class(values)));
%! end
%! net = struct('junctions', zeros(0, 2), 'fixed', [], 'pipes', zeros(0, 7));
%! assert(isempty(ricemath.fluidnetwork.check_slices(net, [], [], [])));

%!test
%! % Given a short buffer or malformed model, when called, then validation rejects it.
%! net = struct('junctions', [0, 1], 'fixed', 10, 'pipes', [1, 0, 1, 1, 1, 0, 1]);
%! calls = {@() ricemath.fluidnetwork.check_slices(net, zeros(3, 1), 0, 0), ...
%!          @() ricemath.fluidnetwork.check_slices(net, zeros(4, 1), [], 0), ...
%!          @() ricemath.fluidnetwork.check_slices(net, zeros(4, 1), 0, []), ...
%!          @() ricemath.fluidnetwork.gga_solve(net, 1, struct()), ...
%!          @() ricemath.fluidnetwork.curve_tank_level([], 1), ...
%!          @() ricemath.fluidnetwork.curve_tank_fill_time([], 1, 1), ...
%!          @() ricemath.fluidnetwork.curve_tank_step([], 1, 1, 1)};
%! for index = 1:numel(calls)
%!     caught = false;
%!     try, calls{index}(); catch err
%!         caught = true; assert(err.identifier, 'ricemath:fluidnetwork:invalid_input');
%!     end
%!     assert(caught);
%! end
