function [result, err] = ricemath_fluidnetwork_call(name, args, slices)
    % RICEMATH_FLUIDNETWORK_CALL Broadcast real inputs and call the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 3 && slices
        [result, err] = slice_call(name, args);
        err = finish_error(err, nargout);
        return
    end
    if any(cellfun(@isstruct, args))
        [result, err] = measured_call(name, args);
        err = finish_error(err, nargout);
        return
    end
    precision = 'double';
    shape = 0;
    for index = 1:numel(args)
        value = real_array(args{index});
        if isa(args{index}, 'single')
            precision = 'single';
        end
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch
            error('ricemath:fluidnetwork:invalid_input', 'Input shapes cannot broadcast.');
        end
    end
    for index = 1:numel(args)
        args{index} = double(bsxfun(@plus, cast(args{index}, precision), shape));
    end
    [result, err] = ricemath_fluidnetwork_mex(name, strcmp(precision, 'single'), args{:});
    err = finish_error(err, nargout);
    if ~isempty(err)
        return
    end
    result = cast(result, precision);
    if size(result, 2) == 1
        result = reshape(result, size(shape));
    elseif isscalar(shape)
        result = reshape(result, 1, []);
    else
        result = reshape(result, [size(shape), size(result, 2)]);
    end
end

function [result, err] = measured_call(name, args)
    count = numel(args);
    x = zeros(1, count);
    s = zeros(1, count);
    narrow = false;
    for index = 1:count
        item = args{index};
        if isstruct(item)
            [x(index), s(index), narrow] = measured_pair(item, index, narrow);
        else
            [x(index), narrow] = measured_number(item, index, 'value', narrow);
        end
    end
    [raw, err] = ricemath_fluidnetwork_mex('measured', name, narrow, x, s);
    result = [];
    if ~isempty(err)
        return
    end
    for k = 1:numel(raw.value)
        kind = bitand(raw.note(k), 255);
        position = floor(raw.note(k) / 256);
        label = '';
        if position > 0
            label = raw.inputs{position};
        end
        entry = struct('value', raw.value(k), 'std_dev', raw.std_dev(k), ...
                       'gradient', raw.gradient(k, :), 'unavailable', '');
        if kind == 1
            warning('ricemath:fluidnetwork:near_limit', 'near_limit: %s', label);
        elseif kind == 2
            entry.unavailable = strtrim(sprintf('%s %s', raw.text{k}, label));
        end
        if narrow
            entry = structfun(@single_field, entry, 'UniformOutput', false);
        end
        result = [result, entry]; %#ok<AGROW>
    end
end

function value = single_field(value)
    if isnumeric(value)
        value = single(value);
    end
end

function [value, narrow] = measured_number(item, index, field, narrow)
    if ~isnumeric(item) || ~isreal(item) || issparse(item) || ~isscalar(item)
        error('ricemath:fluidnetwork:invalid_input', ...
              'invalid input %s: argument %d must be a real scalar', field, index);
    end
    narrow = narrow || isa(item, 'single');
    value = double(item);
end

function [value, deviation, narrow] = measured_pair(item, index, narrow)
    if ~isscalar(item)
        error('ricemath:fluidnetwork:invalid_input', ...
              'invalid input value: argument %d is a struct array', index);
    end
    if ~isequal(sort(fieldnames(item)), {'std_dev'; 'value'})
        error('ricemath:fluidnetwork:invalid_input', ...
              'invalid input std_dev: argument %d needs the fields value and std_dev', index);
    end
    [value, narrow] = measured_number(item.value, index, 'value', narrow);
    [deviation, narrow] = measured_number(item.std_dev, index, 'std_dev', narrow);
end

function [result, err] = slice_call(name, args)
    narrow = any(cellfun(@(value) isa(value, 'single'), args));
    pending = @() [];
    if strcmp(name, 'gga_solve')
        [args{2}, pending] = ricemath_fluidnetwork_guard(args{2});
    end
    for index = 1:numel(args)
        if isstruct(args{index})
            if ~isscalar(args{index})
                error('ricemath:fluidnetwork:invalid_input', 'Expected a scalar struct.');
            end
            narrow = narrow || any(cellfun(@(v) isa(v, 'single'), struct2cell(args{index})));
            args{index} = structfun(@real_array, args{index}, 'UniformOutput', false);
        elseif ~isa(args{index}, 'function_handle') && ~ischar(args{index})
            args{index} = real_array(args{index});
        end
    end
    try
        [result, err] = ricemath_fluidnetwork_mex(name, narrow, args{:});
    catch thrown
        pending();
        rethrow(thrown);
    end
    pending();
    if narrow
        if isstruct(result)
            result = structfun(@single_field, result, 'UniformOutput', false);
        else
            result = single(result);
        end
    end
end

function result = real_array(value)
    if ~isnumeric(value) || ~isreal(value) || issparse(value)
        error('ricemath:fluidnetwork:invalid_input', 'Expected real full fields.');
    end
    result = double(value);
end

function err = finish_error(err, outputs)
    if isempty(err)
        return
    end
    switch err.kind_name
        case 'invalid_input'
            message = sprintf('invalid input %s: %s', err.field, err.reason);
        case 'singular'
            message = sprintf('singular: junction %.17g has no path to a fixed-head node', ...
                              err.index);
        case 'no_convergence'
            message = sprintf('no convergence after %.17g iterations', err.found);
        case 'no_value'
            message = ['no value: ', err.reason];
        case 'parse'
            message = sprintf('parse error at line %.17g: %s', err.index, err.reason);
        otherwise
            message = [err.field, ': ', err.reason];
    end
    err.message = message;
    fields = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for index = 1:numel(fields)
        if ~bitget(uint32(err.set), index)
            err = rmfield(err, fields{index});
        end
    end
    if outputs < 2
        error(['ricemath:fluidnetwork:', err.kind_name], '%s', message);
    end
end
