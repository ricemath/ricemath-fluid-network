function test_part1()
    % TEST_PART1 Verify scalar bindings, broadcasting, errors, and discovery.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given native Rust results, when three modules run, then their bits agree.
%! % Expected bits come from the gate's one native Rust fixture_results run.
%! fid = fopen(getenv('RICEMATH_FLUID_NETWORK_RESULTS'), 'r');
%! assert(fid >= 0);
%! cleanup = onCleanup(@() fclose(fid));
%! data = textscan(fid, '%s %s %d %d %s %s %d %s', 'Delimiter', char(9));
%! names = {'reynolds', 'hazen_williams_resistance', 'flow_unit_factor'};
%! ids = [2, 8, 16];
%! types = {'f64', 'f32'};
%! for precision = 1:2
%!     for index = 1:3
%!         row = find(strcmp(data{2}, types{precision}) & data{3} == ids(index) & data{7} == 0, 1);
%!         assert(~isempty(row));
%!         args = cellfun(@hex2num, strsplit(data{5}{row}, ','), 'UniformOutput', false);
%!         if precision == 2, args = cellfun(@single, args, 'UniformOutput', false); end
%!         result = feval(['ricemath.fluidnetwork.', names{index}], args{:});
%!         assert(isa(result, class(args{1})));
%!         assert(typecast(double(result), 'uint64'), typecast(hex2num(data{6}{row}), 'uint64'));
%!     end
%! end
%!test
%! % Given row and column inputs, when broadcast, then the result keeps the shape.
%! result = ricemath.fluidnetwork.reynolds([1, 2, 3], [1; 2], 1);
%! assert(size(result), [2, 3]);
%! assert(result(2, 3), ricemath.fluidnetwork.reynolds(3, 2, 1));
%! assert(isa(ricemath.fluidnetwork.reynolds(single(1), 2, 1), 'single'));
%! assert(size(ricemath.fluidnetwork.minor_loss(zeros(0, 3), 1, 1)), [0, 3, 2]);
%! fail('ricemath.fluidnetwork.reynolds(1, -1, 1)', '');
%! try
%!     ricemath.fluidnetwork.reynolds(1, -1, 1);
%! catch err
%!     assert(err.identifier, 'ricemath:fluidnetwork:invalid_input');
%!     assert(~isempty(strfind(err.message, 'diameter')));
%! end
%!test
%! % Given the header list, when discovered, then every function has a wrapper.
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(text));
%! assert(sort(names(:)), sort(ricemath_fluidnetwork_mex('functions')(:)));
%! for index = 1:numel(names)
%!     assert(~isempty(which(['ricemath.fluidnetwork.', names{index}])));
%! end
%! cargo = fileread('Cargo.toml');
%! version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.fluidnetwork.version(), version{1});
%!test
%! % Given generated output is edited, when checked, then a diff rejects it.
%! root = tempname('target/matlab');
%! mkdir(fullfile(root, 'tools', 'matlab')); mkdir(fullfile(root, 'capi', 'include'));
%! copyfile('tools/matlab/gen_mex.py', fullfile(root, 'tools', 'matlab'));
%! copyfile('capi/include/ricemath_fluidnetwork.h', fullfile(root, 'capi', 'include'));
%! command = ['python3 -I "', fullfile(root, 'tools', 'matlab', 'gen_mex.py'), '"'];
%! assert(system(command), 0);
%! file = fullfile(root, 'matlab', 'generated', 'miss_hit.cfg');
%! fid = fopen(file, 'a'); fprintf(fid, '# simulated edit\n'); fclose(fid);
%! [status, text] = system([command, ' --check']);
%! assert(status, 1); assert(~isempty(strfind(text, '-# simulated edit')));
%! rmdir(root, 's');

%!test
%! % Given incompatible shapes, when broadcast, then the gateway identifier is stable.
%! caught = false;
%! try
%!     ricemath.fluidnetwork.reynolds(ones(2, 3), ones(4, 1), 1);
%! catch err
%!     caught = true;
%!     assert(err.identifier, 'ricemath:fluidnetwork:invalid_input');
%! end
%! assert(caught);

%!test
%! % Given a malformed fixed array, when wrapped, then no entries are silently ignored.
%! calls = {@() ricemath.fluidnetwork.pump_gain([1, 2, 3, 4], 1, 1), ...
%!          @() ricemath.fluidnetwork.pump_curve_three_points(ones(4, 2)), ...
%!          @() ricemath.fluidnetwork.pump_gain('abc', 1, 1), ...
%!          @() ricemath.fluidnetwork.tank_area(struct('diameter', 1))};
%! for index = 1:numel(calls)
%!     caught = false;
%!     try
%!         calls{index}();
%!     catch err
%!         caught = true;
%!         assert(err.identifier, 'ricemath:fluidnetwork:invalid_input');
%!     end
%!     assert(caught);
%! end
