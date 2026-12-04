function result = ricemath_fluidnetwork_call(name, args)
    % RICEMATH_FLUIDNETWORK_CALL Broadcast real inputs and call the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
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
