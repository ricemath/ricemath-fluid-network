function result = ricemath_fluidnetwork_call(name, args, slices)
    % RICEMATH_FLUIDNETWORK_CALL Broadcast real inputs and call the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 3 && slices
        result = slice_call(name, args);
        return
    end
    precision = 'double';
    shape = 0;
    for index = 1:numel(args)
        value = args{index};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            error('ricemath:fluidnetwork:invalid_input', 'Inputs must be real full arrays.');
        end
        if isa(value, 'single')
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
    result = cast(ricemath_fluidnetwork_mex(name, strcmp(precision, 'single'), args{:}), precision);
    if size(result, 2) == 1
        result = reshape(result, size(shape));
    elseif isscalar(shape)
        result = reshape(result, 1, []);
    else
        result = reshape(result, [size(shape), size(result, 2)]);
    end
end

function result = slice_call(name, args)
    % Prepare compound inputs without broadcasting slice lengths.
    narrow = any(cellfun(@(value) isa(value, 'single'), args));
    pending = @() [];
    if strcmp(name, 'gga_solve')
        [args{2}, pending] = ricemath_fluidnetwork_guard(args{2});
    end
    for index = 1:numel(args)
        value = args{index};
        if isstruct(value)
            if ~isscalar(value)
                error('ricemath:fluidnetwork:invalid_input', 'Expected a scalar struct.');
            end
            fields = fieldnames(value);
            for field = 1:numel(fields)
                entry = value.(fields{field});
                narrow = narrow || isa(entry, 'single');
                value.(fields{field}) = real_array(entry);
            end
        elseif isnumeric(value) && isreal(value) && ~issparse(value)
            value = double(value);
        elseif ~isa(value, 'function_handle')
            error('ricemath:fluidnetwork:invalid_input', 'Expected real full numeric input.');
        end
        args{index} = value;
    end
    try
        result = ricemath_fluidnetwork_mex(name, narrow, args{:});
    catch err
        pending();
        rethrow(err);
    end
    pending();
    if narrow
        if isstruct(result)
            fields = fieldnames(result);
            for field = 1:numel(fields)
                result.(fields{field}) = single(result.(fields{field}));
            end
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
