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
%! names = {'reynolds', 'hazen_williams_resistance', 'flow_unit_factor'};
%! ids = [2, 8, 16];
%! seen = zeros(2, 3);
%! while true
%!     line = fgetl(fid);
%!     if ~ischar(line), break; end
%!     parts = strsplit(line, char(9));
%!     if numel(parts) ~= 8 || ~strcmp(parts{7}, '0'), continue; end
%!     which = find(ids == str2double(parts{3}), 1);
%!     if isempty(which), continue; end
%!     precision = 1 + strcmp(parts{2}, 'f32');
%!     if seen(precision, which), continue; end
%!     hexes = strsplit(parts{5}, ',');
%!     args = cellfun(@hex2num, hexes, 'UniformOutput', false);
%!     if precision == 2, args = cellfun(@single, args, 'UniformOutput', false); end
%!     result = feval(['ricemath.fluidnetwork.', names{which}], args{:});
%!     assert(typecast(double(result), 'uint64'), typecast(hex2num(parts{6}), 'uint64'));
%!     seen(precision, which) = 1;
%! end
%! assert(all(seen(:)));

%!test
%! % Given row and column inputs, when broadcast, then the result keeps the shape.
%! result = ricemath.fluidnetwork.reynolds([1, 2, 3], [1; 2], 1);
%! assert(size(result), [2, 3]);
%! assert(result(2, 3), ricemath.fluidnetwork.reynolds(3, 2, 1));
%! assert(isa(ricemath.fluidnetwork.reynolds(single(1), 2, 1), 'single'));
%! assert(size(ricemath.fluidnetwork.minor_loss(zeros(0, 3), 1, 1)), [0, 3, 2]);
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
