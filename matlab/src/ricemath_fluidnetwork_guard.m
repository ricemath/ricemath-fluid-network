function [guarded, pending] = ricemath_fluidnetwork_guard(loss)
    % RICEMATH_FLUIDNETWORK_GUARD Retain callback exceptions until the library returns.
    % Copyright (c) 2026 Kevin J. Rice
    if ~isa(loss, 'function_handle')
        error('ricemath:fluidnetwork:invalid_input', 'Loss must be a function handle.');
    end
    saved = [];
    guarded = @nEvaluate;
    pending = @nRaiseSaved;

    function pair = nEvaluate(index, flow)
        pair = [NaN; NaN];
        if ~isempty(saved)
            return
        end
        try
            [head, slope] = loss(index, flow);
            if ~isnumeric(head) || ~isreal(head) || ~isscalar(head) || ...
               ~isnumeric(slope) || ~isreal(slope) || ~isscalar(slope)
                error('ricemath:fluidnetwork:callback', 'Loss must return two real scalars.');
            end
            pair = double([head; slope]);
        catch err
            saved = err;
        end
    end

    function nRaiseSaved()
        if ~isempty(saved)
            rethrow(saved);
        end
    end

end
