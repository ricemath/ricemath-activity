function varargout = ricemath_activity_call(name, varargin)
    % RICEMATH_ACTIVITY_CALL Call one function of the MEX gateway.
    %   [result, err] = ricemath_activity_call(name, arg1, arg2, ...)
    %   [first, second, err] = ricemath_activity_call(name, arg1, arg2, ...)
    %
    % This is a plain function on the path (not in a private folder), because Octave does not
    % find private functions of a namespace folder. The wrappers of ricemath.activity call it.
    %
    % Inputs:
    %   name: character vector, a function name of the gateway or the command 'version'
    %   varargin: real double or single arrays
    % Outputs:
    %   varargout: the results of the gateway, shaped like the inputs; an extra final
    %   output returns [] on success or a struct with the full C status, kind_name,
    %   message, field, reason and only the numeric detail fields marked present.
    %   A C error empties every result. Pair functions retain their two result outputs.
    % Errors: ricemath:activity:<kind name> for a C status, with the detail text of the library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    if ~ischar(name)
        error('ricemath:activity:invalid_input', 'name must be a character vector');
    end
    check = @() [];
    if any(strcmp(name, {'bubble_pressure', 'dew_pressure'})) && numel(varargin) == 3
        [varargin{3}, check] = ricemath_activity_guard(varargin{3});
    end
    if strcmp(name, 'version')
        varargout{1} = ricemath_activity_mex(name);
        return
    end
    if any(cellfun(@isstruct, varargin))
        [mask, ~, ~] = ricemath_activity_u_layout(name);
        if ~isempty(mask)
            [varargout{1:max(nargout, 1)}] = ricemath_activity_uncertain(name, varargin{:});
            return
        end
    end
    pairs = {'margules_ln_gamma', 'van_laar_ln_gamma', 'margules_ln_gamma_dx', ...
             'van_laar_ln_gamma_dx', 'bubble_pressure', 'dew_pressure'};
    count = 1 + any(strcmp(name, pairs));
    if nargout > count + 1
        error('ricemath:activity:invalid_input', 'too many outputs');
    end
    results = cell(1, count + 1);
    try
        [results{:}] = ricemath_activity_mex(name, varargin{:});
    catch err
        check();
        rethrow(err);
    end
    check();
    err = results{end};
    if ~isempty(err)
        switch err.kind_name
            case 'invalid_input'
                err.message = sprintf('invalid input %s: %s', err.field, err.reason);
            case 'no_value'
                err.message = ['no value: ' err.reason];
            case 'not_converged'
                err.message = sprintf('not converged after %.17g steps', double(err.found));
            otherwise
                err.message = err.reason;
        end
        if nargout <= count
            error(['ricemath:activity:' err.kind_name], '%s', err.message);
        end
    end
    results{end} = err;
    varargout = results(1:max(nargout, 1));
end
