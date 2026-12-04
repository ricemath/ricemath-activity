function [guarded, check] = ricemath_activity_guard(callback)
    % RICEMATH_ACTIVITY_GUARD Keep callback errors until the C call has returned.
    % Inputs: callback, a function handle returning one logarithm per component.
    % Outputs: guarded handle and a handle that rethrows the saved exception.
    % Copyright (c) 2026 Kevin J. Rice
    if ~isa(callback, 'function_handle')
        error('ricemath:activity:invalid_input', 'callback must be a function handle');
    end
    saved = [];
    guarded = @Invoke;
    check = @Finish;

    function out = Invoke(x)
        out = NaN;
        if ~isempty(saved)
            return
        end
        try
            out = callback(x);
            if ~isnumeric(out) || ~isreal(out) || issparse(out) || ...
                    ~isvector(out) || numel(out) ~= numel(x)
                error('ricemath:activity:callback', ...
                      'callback must return one real value per component');
            end
            out = cast(out, class(x));
        catch err
            saved = err;
            out = NaN;
        end
    end

    function Finish()
        if ~isempty(saved)
            rethrow(saved);
        end
    end

end
