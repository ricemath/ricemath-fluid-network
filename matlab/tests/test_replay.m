function test_replay(errors_only)
    % TEST_REPLAY Compare bound public wrappers with native fixture result bits and status.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        errors_only = false;
    end
    path = getenv('RICEMATH_FLUID_NETWORK_RESULTS');
    assert(~isempty(path), 'RICEMATH_FLUID_NETWORK_RESULTS must name the native results file');
    fid = fopen(path, 'r');
    assert(fid >= 0, 'Cannot open RICEMATH_FLUID_NETWORK_RESULTS');
    cleanup = onCleanup(@() fclose(fid));
    [names, bound] = catalogue();
    count = 0;
    replayed = 0;
    differences = 0;
    ended = false;
    seen = {};
    kinds = [];
    while true
        line = fgetl(fid);
        if ~ischar(line)
            break
        end
        assert(~ended, 'Data after END');
        if strncmp(line, 'END ', 4)
            assert(str2double(line(5:end)), count);
            ended = true;
            continue
        end
        fields = strsplit(line, char(9));
        assert(numel(fields), 8);
        assert(fields{1}, 'R');
        assert(any(strcmp(fields{2}, {'f32', 'f64'})));
        assert(str2double(fields{4}), count);
        count = count + 1;
        name = names{str2double(fields{3}) + 1};
        if ~any(strcmp(bound, name))
            assert(unbound_ok(name));
            continue
        end
        kind = mod(str2double(fields{7}), 256);
        if errors_only && (kind == 0 || any(kinds == kind))
            continue
        end
        args = num2cell(reshape(decode(fields{5}), 1, []));
        if strcmp(fields{2}, 'f32')
            args = cellfun(@single, args, 'UniformOutput', false);
        end
        args = wrapper_args(name, args);
        [result, err] = feval(['ricemath.fluidnetwork.', name], args{:});
        [status, field] = error_fields(err);
        if errors_only
            check_thrown(name, args, err);
            kinds(end + 1) = kind;
        end
        if isstruct(result)
            values = struct2cell(result);
            result = vertcat(values{:});
        end
        expected = decode(fields{6});
        equal = isequal(num2hex(double(result(:))), num2hex(expected(:)));
        if different(equal, status, field, fields)
            differences = differences + 1;
            if differences <= 10
                fprintf('Difference at line %d, function %s (%s)\n', count, name, fields{2});
            end
        end
        replayed = replayed + 1;
        seen{end + 1} = [fields{2}, ':', name];
    end
    assert(ended, 'Missing END');
    check_coverage(errors_only, bound, seen);
    fprintf('MATLAB replay: %d rows read, %d bound rows replayed, %d differences.\n', ...
            count, replayed, differences);
    assert(differences, 0);
    if errors_only
        assert(all(ismember([1, 2, 4], kinds)), 'Missing fixture error kinds');
    end
end

function ok = unbound_ok(name)
    ok = any(strcmp(name, {'eps_run', 'inp_counts', 'inp_read'})) || ...
         strncmp(name, 'controls_apply_', 15) || strncmp(name, 'inp_', 4);
end

function names = no_fixture()
    % No generated fixture rows exist yet for the water quality and tank event functions.
    names = {'bulk_decay', 'wall_rate_first_order', 'node_mix', 'pipe_travel_time', ...
             'pipe_step_outlet_lag', 'tank_cmix_step', 'tank_fifo_outflow', ...
             'tank_lifo_outflow', 'tank_event_time_lin', 'curve_tank_event_time_lin', ...
             'event_step', 'inp_length_factor', 'inp_diameter_factor', ...
             'hazen_williams_loss_rhw', 'darcy_weisbach_loss_cw', ...
             'controls_apply_time', 'controls_apply_pressure', 'controls_apply_rules', ...
             'inp_times_read', 'inp_pattern_read', 'inp_curve_read', 'inp_pump_read', ...
             'inp_valve_read', 'inp_convert_si'};
end

function [names, bound] = catalogue()
    header = fileread('capi/include/ricemath_fluidnetwork.h');
    names = regexp(header, 'int32_t rm_fluidnetwork_([a-z0-9_]+)\(', 'tokens');
    names = cellfun(@(entry) entry{1}, names, 'UniformOutput', false);
    names = names(cellfun(@(name) isempty(regexp(name, '_f32$|^error_', 'once')), names));
    bound = ricemath_fluidnetwork_mex('functions');
end

function values = decode(text)
    values = [];
    if ~strcmp(text, '-')
        assert(mod(numel(text) + 1, 17), 0);
        words = reshape([text, ','], 17, []).';
        assert(all(words(:, 17) == ','));
        digits = words(:, 1:16);
        assert(all(ismember(digits(:), '0123456789abcdef')));
        values = hex2num(digits);
    end
end

function [status, field] = error_fields(err)
    status = 0;
    field = '-';
    if ~isempty(err)
        status = err.status;
        if ~isempty(err.field)
            field = err.field;
        end
        assert(ischar(err.reason));
        assert(ischar(err.message));
    end
end

function check_coverage(errors_only, bound, seen)
    if errors_only
        return
    end
    for precision = {'f64', 'f32'}
        expected = strcat(precision{1}, ':', setdiff(bound, [{'version'}, no_fixture()]));
        assert(all(ismember(expected, seen)), 'Missing bound function or precision');
    end
end

function differs = different(equal, status, field, fields)
    differs = ~equal || status ~= str2double(fields{7}) || ~strcmp(field, fields{8});
end

function check_thrown(name, args, err)
    caught = false;
    try
        feval(['ricemath.fluidnetwork.', name], args{:});
    catch thrown
        caught = true;
        assert(thrown.identifier, ['ricemath:fluidnetwork:', err.kind_name]);
        assert(thrown.message, err.message);
    end
    assert(caught);
    if strcmp(err.kind_name, 'singular')
        assert(isfield(err, 'index'));
    end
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
%! % Given native fixture results, when replayed, then bits, status and detail fields agree.
%! test_replay();

%!test
%! % Given no results path, when replay starts, then the error names the environment variable.
%! previous = getenv('RICEMATH_FLUID_NETWORK_RESULTS');
%! cleanup = onCleanup(@() setenv('RICEMATH_FLUID_NETWORK_RESULTS', previous));
%! setenv('RICEMATH_FLUID_NETWORK_RESULTS', '');
%! fail('test_replay()', 'RICEMATH_FLUID_NETWORK_RESULTS');
