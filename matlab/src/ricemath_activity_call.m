function varargout = ricemath_activity_call(name, varargin)
    % RICEMATH_ACTIVITY_CALL Call one function of the MEX gateway.
    %   [a, b] = ricemath_activity_call(name, arg1, arg2, ...)
    %
    % This is a plain function on the path (not in a private folder), because Octave does not
    % find private functions of a namespace folder. The wrappers of ricemath.activity call it.
    %
    % Inputs:
    %   name: character vector, a function name of the gateway or the command 'version'
    %   varargin: real double or single arrays
    % Outputs:
    %   varargout: the results of the gateway, shaped like the inputs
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
    try
        [varargout{1:max(nargout, 1)}] = ricemath_activity_mex(name, varargin{:});
    catch err
        check();
        rethrow(err);
    end
    check();
end
