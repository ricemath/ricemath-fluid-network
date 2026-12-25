function test_part1()
    % TEST_PART1 Verify scalar bindings, broadcasting, errors, and discovery.
    % Copyright (c) 2026 Kevin J. Rice
    fid = fopen(getenv('RICEMATH_FLUID_NETWORK_RESULTS'), 'r');
    assert(fid >= 0);
    cleanup = onCleanup(@() fclose(fid));
    data = textscan(fid, '%s %s %d %d %s %s %d %s', 'Delimiter', char(9));
    clear cleanup;
    header = fileread('capi/include/ricemath_fluidnetwork.h');
    catalogue = regexp(header, 'int32_t rm_fluidnetwork_([a-z0-9_]+)\(', 'tokens');
    catalogue = cellfun(@(entry) entry{1}, catalogue, 'UniformOutput', false);
    catalogue = catalogue(~cellfun(@(name) ~isempty(regexp(name, '_f32$|^error_', 'once')), ...
                                   catalogue));
    bound = ricemath_fluidnetwork_mex('functions');
    % Each name here has a reason: the gateway has no marshalling for the id tables of
    % inp_read, inp_counts and inp_write, and eps_run, eps_run_curve_euler, eps_run_curve_trap
    % and sparse_pcg_solve take model records.
    missing = {'eps_run'; 'eps_run_curve_euler'; 'eps_run_curve_trap'; 'inp_counts'; ...
               'inp_read'; 'sparse_pcg_solve'; 'inp_write'};
    assert(sort(setdiff(catalogue(:), bound(:))), sort(missing));
    seen = {};
    for row = 1:numel(data{2})
        if ~strcmp(data{1}{row}, 'R')
            continue
        end
        name = catalogue{double(data{3}(row)) + 1};
        if any(strcmp(missing, name))
            continue
        end
        args = cellfun(@hex2num, strsplit(data{5}{row}, ','), 'UniformOutput', false);
        if strcmp(data{2}{row}, 'f32')
            args = cellfun(@single, args, 'UniformOutput', false);
        end
        args = wrapper_args(name, args);
        caught = false;
        try
            result = feval(['ricemath.fluidnetwork.', name], args{:});
            if isstruct(result)
                fields = struct2cell(result);
                result = vertcat(fields{:});
            end
        catch err
            caught = true;
            kinds = {'invalid_input', 'singular', 'no_convergence', 'no_value', 'parse'};
            kind = mod(double(data{7}(row)), 256);
            assert(kind >= 1 && kind <= numel(kinds));
            assert(err.identifier, ['ricemath:fluidnetwork:', kinds{kind}]);
            if ~strcmp(data{8}{row}, '-')
                assert(~isempty(strfind(err.message, data{8}{row})));
            end
        end
        assert(caught, data{7}(row) ~= 0);
        if ~caught
            expected = [];
            if ~strcmp(data{6}{row}, '-')
                expected = cellfun(@hex2num, strsplit(data{6}{row}, ','));
            end
            assert(typecast(double(result(:)), 'uint64'), typecast(expected(:), 'uint64'));
            precision = 'double';
            if strcmp(data{2}{row}, 'f32')
                precision = 'single';
            end
            assert(isa(result, precision));
        end
        seen{end + 1} = name;
    end
    assert(sort(unique(seen(:))), sort(setdiff(bound(:), [{'version'}; no_fixture()])));
    fprintf('Replayed %d native cases across %d functions.\n', numel(seen), numel(unique(seen)));
end

function args = wrapper_args(name, args)
    switch name
        case {'pattern_factor', 'ldlt_solve'}
            count = double(args{1});
            args = {[args{2:count + 1}].', args{count + 2:end}};
            if strcmp(name, 'ldlt_solve')
                args = {args{1}, [args{2:end}].'};
            end
        case {'curve_tank_volume', 'curve_tank_level', ...
              'curve_tank_fill_time', 'curve_tank_step'}
            count = double(args{1});
            args = {reshape([args{2:2 * count + 1}], 2, count).', ...
                    args{2 * count + 2:end}};
        case {'check_slices', 'gga_solve'}
            net = struct();
            fields = {'junctions', 'fixed', 'pipes'};
            widths = [2, 1, 7];
            for index = 1:3
                count = double(args{1});
                last = count * widths(index) + 1;
                net.(fields{index}) = reshape([args{2:last}], widths(index), count).';
                args = args(last + 1:end);
            end
            if strcmp(name, 'gga_solve')
                options = struct('tolerance', args{2}, 'max_iterations', args{3});
                args = {net, @(k, q) replay_loss(net.pipes, k, q), options};
            else
                count = double(args{1});
                work = [args{2:count + 1}].';
                args = args(count + 2:end);
                count = double(args{1});
                args = {net, work, [args{2:count + 1}].', [args{count + 2:end}].'};
            end
        case 'pipe_loss'
            law = struct('kind', args{1}, 'viscosity', args{2});
            pipe = cell2struct(args(3:9), ...
                               {'start', 'end', 'length', 'diameter', 'roughness', ...
                                'minor_loss', 'open'}, 2);
            args = {law, pipe, args{10}};
        case 'pump_curve_three_points'
            args = {reshape([args{:}], 2, 3).'};
        case {'pump_gain', 'pump_flow_at_head'}
            args = {[args{1:3}], args{4:end}};
        case {'tank_area', 'tank_volume', 'tank_step', 'tank_fill_time'}
            tank = cell2struct(args(1:5), ...
                               {'elevation', 'init_level', 'min_level', 'max_level', ...
                                'diameter'}, 2);
            args = {tank, args{6:end}};
    end
end

function [head, slope] = replay_loss(pipes, index, flow)
    % REPLAY_LOSS Match the native reference callback using the public pipe law.
    args = wrapper_args('pipe_loss', [{0, 0}, ...
                                      num2cell(pipes(double(index) + 1, :)), {flow}]);
    pair = ricemath.fluidnetwork.pipe_loss(args{:});
    head = pair(1);
    slope = pair(2);
end

%!test
%! % Given native references for every bound function, when replayed, then bits and errors agree.
%! test_part1();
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
%! mkdir(fullfile(root, 'capi', 'src'));
%! copyfile('tools/matlab/gen_mex.py', fullfile(root, 'tools', 'matlab'));
%! copyfile('capi/include/ricemath_fluidnetwork.h', fullfile(root, 'capi', 'include'));
%! copyfile('capi/src/uncertain.rs', fullfile(root, 'capi', 'src'));
%! command = ['python3 -I "', fullfile(root, 'tools', 'matlab', 'gen_mex.py'), '"'];
%! assert(system(command), 0);
%! file = fullfile(root, 'matlab', 'generated', 'miss_hit.cfg');
%! fid = fopen(file, 'wb'); fprintf(fid, 'enable: false\r\n'); fclose(fid);
%! [status, text] = system([command, ' --check']);
%! assert(status, 1); assert(~isempty(strfind(text, 'generated file mismatch')));
%! assert(system(command), 0);
%! fid = fopen(file, 'a'); fprintf(fid, '# simulated edit\n'); fclose(fid);
%! [status, text] = system([command, ' --check']);
%! assert(status, 1); assert(~isempty(strfind(text, '-# simulated edit')));
%! assert(system(command), 0);
%! stale = fullfile(root, 'matlab', 'generated', 'stale.m');
%! fid = fopen(stale, 'w'); fprintf(fid, '%% stale generated file\n'); fclose(fid);
%! [status, text] = system([command, ' --check']);
%! assert(status, 1); assert(~isempty(strfind(text, '-% stale generated file')));
%! assert(system(command), 0);
%! movefile(file, fullfile(root, 'missing.cfg'));
%! [status, text] = system([command, ' --check']);
%! assert(status, 1); assert(~isempty(strfind(text, '+enable: false')));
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

function names = no_fixture()
    % No generated fixture rows exist yet for the water quality and tank event functions.
    names = {'bulk_decay'; 'wall_rate_first_order'; 'node_mix'; 'pipe_travel_time'; ...
             'pipe_step_outlet_lag'; 'tank_cmix_step'; 'tank_fifo_outflow'; ...
             'tank_lifo_outflow'; 'tank_event_time_lin'; 'curve_tank_event_time_lin'; ...
             'event_step'; 'inp_length_factor'; 'inp_diameter_factor'; ...
             'hazen_williams_loss_rhw'; 'darcy_weisbach_loss_cw'; ...
             'controls_apply_time'; 'controls_apply_pressure'; 'controls_apply_rules'; ...
             'inp_times_read'; 'inp_pattern_read'; 'inp_curve_read'; 'inp_pump_read'; ...
             'inp_valve_read'; 'inp_convert_si'};
end
