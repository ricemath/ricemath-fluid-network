% Copyright (c) 2026 Kevin J. Rice
%!test
%! % Given simple inputs, when wrappers run, then bits from one native Rust run agree.
%! curve = [0, 0; 2, 8];
%! names = {'pattern_factor', 'curve_tank_volume', 'curve_tank_level', ...
%!          'curve_tank_fill_time', 'curve_tank_step'};
%! args = {{[2, 4], 1, 1}, {curve, 1}, {curve, 4}, {curve, 1, 2}, {curve, 1, 2, 1}};
%! bits = num2hex([4; 4; 1; 2; 1.5]);
%! for index = 1:numel(names)
%!     for narrow = [false, true]
%!         input = args{index};
%!         if narrow, input = cellfun(@single, input, 'UniformOutput', false); end
%!         value = feval(['ricemath.fluidnetwork.', names{index}], input{:});
%!         assert(num2hex(double(value)), bits(index, :));
%!     end
%! end
%! net = struct('junctions', [0, 1], 'fixed', 10, 'pipes', [1, 0, 1, 1, 1, 0, 1]);
%! for narrow = [false, true]
%!     values = [4, 2, 2, 3, 99]; rhs = [6, 5];
%!     if narrow, values = single(values); rhs = single(rhs); end
%!     result = ricemath.fluidnetwork.ldlt_solve(values, rhs);
%!     assert(num2hex(double(result.a)), num2hex([4; 2; 0.5; 2; 99]));
%!     assert(isa(result.b, class(values)));
%!     assert(typecast(double(result.b), 'uint64'), typecast([1; 1], 'uint64'));
%!     assert(values(end), cast(99, class(values)));
%!     net.junctions = cast(net.junctions, class(values));
%!     assert(isempty(ricemath.fluidnetwork.check_slices(net, zeros(4, 1), 0, 0)));
%!     result = ricemath.fluidnetwork.gga_solve(net, @(k, q) deal(q, 1), ...
%!              struct('tolerance', 1e-8, 'max_iterations', 100));
%!     assert(isa(result.heads, class(values))); assert(result.heads, cast(9, class(values)));
%!     assert(result.flows, cast(1, class(values))); assert(size(result.heads), [1, 1]);
%!     assert(double(result.iterations), 3); assert(double(result.change), 0);
%! end
%!test
%! % Given invalid lengths, when called, then the C input identifier is retained.
%! net = struct('junctions', [0, 1], 'fixed', 10, 'pipes', [1, 0, 1, 1, 1, 0, 1]);
%! calls = {@() ricemath.fluidnetwork.ldlt_solve([], 1), ...
%!          @() ricemath.fluidnetwork.curve_tank_volume([0, 1, 2], 1), ...
%!          @() ricemath.fluidnetwork.pattern_factor([], 1, 0), ...
%!          @() ricemath.fluidnetwork.pattern_factor(ones(2), 1, 0), ...
%!          @() ricemath.fluidnetwork.pattern_factor(1i, 1, 0), ...
%!          @() ricemath.fluidnetwork.pattern_factor(sparse(1), 1, 0), ...
%!          @() ricemath.fluidnetwork.check_slices(net, zeros(3, 1), 0, 0), ...
%!          @() ricemath.fluidnetwork.check_slices(net, zeros(4, 1), [], 0), ...
%!          @() ricemath.fluidnetwork.check_slices(net, zeros(4, 1), 0, []), ...
%!          @() ricemath.fluidnetwork.gga_solve(net, 1, struct()), ...
%!          @() ricemath.fluidnetwork.curve_tank_level([], 1), ...
%!          @() ricemath.fluidnetwork.curve_tank_fill_time([], 1, 1), ...
%!          @() ricemath.fluidnetwork.curve_tank_step([], 1, 1, 1)};
%! for index = 1:numel(calls)
%!     try, calls{index}(); catch err
%!         assert(err.identifier, 'ricemath:fluidnetwork:invalid_input'); continue;
%!     end
%!     error('Expected invalid_input');
%! end
%! result = ricemath.fluidnetwork.ldlt_solve([], []); assert(size(result.b), [0, 1]);
%! net = struct('junctions', zeros(0, 2), 'fixed', [], 'pipes', zeros(0, 7));
%! assert(isempty(ricemath.fluidnetwork.check_slices(net, [], [], [])));
%!test
%! % Given callback failures, when MEX returns, then the original identifier survives.
%! net = struct('junctions', [0, 1], 'fixed', 10, 'pipes', [1, 0, 1, 1, 1, 0, 1]);
%! options = struct('tolerance', 1e-8, 'max_iterations', 100);
%! callbacks = {@(k, q) error('caller:failure', 'original'), ...
%!              @(k, q) deal([q, q], 1), @(k, q) deal(q, 1i), ...
%!              @(k, q) deal([], 1), @(k, q) deal('a', 1)};
%! for narrow = [false, true]
%!     if narrow, net.junctions = single(net.junctions); end
%!     for index = 1:numel(callbacks)
%!         id = 'ricemath:fluidnetwork:callback'; if index == 1, id = 'caller:failure'; end
%!         try, ricemath.fluidnetwork.gga_solve(net, callbacks{index}, options); catch err
%!             assert(err.identifier, id);
%!             if index == 1, assert(err.message, 'original'); end
%!             continue;
%!         end
%!         error('Expected callback error');
%!     end
%! end
%! result = ricemath.fluidnetwork.gga_solve(net, @(k, q) deal(q, 1), options);
%! assert(result.heads, single(9));
%!test
%! % Given the current C catalogue, when listed, then only unbound forms are skipped.
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! unbound = {'controls_apply_pressure', 'controls_apply_rules', 'controls_apply_time', ...
%!            'eps_run', 'inp_counts', 'inp_read', ...
%!            'inp_pattern_read', 'inp_curve_read', 'inp_pump_read', 'inp_valve_read', ...
%!            'inp_times_read', 'inp_length_factor', 'inp_diameter_factor', 'inp_convert_si', ...
%!            'hazen_williams_loss_rhw', 'darcy_weisbach_loss_cw', 'sparse_pcg_solve', ...
%!            'inp_write'};
%! assert(sort(strsplit(strtrim(text))), sort(unbound));
%!test
%! % Given each unit code, when the two inp factors run, then they equal the Rust values.
%! for code = 0:9
%!     length_set = [1, 0.3048];
%!     diameter_set = [0.001, 0.0254];
%!     length_want = length_set(1 + (code <= 4));
%!     diameter_want = diameter_set(1 + (code <= 4));
%!     assert(ricemath.fluidnetwork.inp_length_factor(code), length_want);
%!     assert(ricemath.fluidnetwork.inp_diameter_factor(code), diameter_want);
%! end
