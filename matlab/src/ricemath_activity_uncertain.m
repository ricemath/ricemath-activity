function varargout = ricemath_activity_uncertain(name, varargin)
    % RICEMATH_ACTIVITY_UNCERTAIN Call a function with numbers that carry an uncertainty.
    %   result = ricemath_activity_uncertain(name, arg1, arg2, ...)
    %
    % An argument is a plain number or a scalar struct with the fields value and std_dev.
    % The inputs count as independent. The result is a scalar struct with the fields value,
    % std_dev, gradient (the partial derivatives of every real input, in the order of the plain
    % function), warnings (cell array) and unavailable (the reason, or '' when available).
    % A pair function returns two such structs. An array of structs is not in scope.
    % A value of the RiceMath uncertain library is a handle in a plain double and cannot be
    % recognized here.
    % Errors: ricemath:activity:<kind name> for a C status, with the detail text of the library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [mask, outputs, names] = ricemath_activity_u_layout(name);
    if numel(varargin) ~= numel(mask)
        error('ricemath:activity:invalid_input', ...
              '%s expects %d input arguments', name, numel(mask));
    end
    values = [];
    deviations = [];
    counts = [];
    for k = 1:numel(mask)
        [value, deviation] = read_argument(varargin{k}, mask(k), names{k});
        if mask(k)
            values(end + 1) = double(value); %#ok<AGROW>
            deviations(end + 1) = double(deviation); %#ok<AGROW>
        else
            counts(end + 1) = double(value); %#ok<AGROW>
        end
    end
    n = numel(values);
    width = n + 3;
    results = cell(1, outputs * width + 1);
    packed = num2cell([values deviations counts]);
    [results{:}] = ricemath_activity_mex([name '_u'], packed{:});
    err = results{end};
    if ~isempty(err)
        if strcmp(err.kind_name, 'invalid_input')
            error('ricemath:activity:invalid_input', 'invalid input %s: %s', err.field, err.reason);
        end
        error(['ricemath:activity:' err.kind_name], '%s', err.reason);
    end
    realnames = names(mask);
    varargout = cell(1, outputs);
    for o = 1:outputs
        base = (o - 1) * width;
        note = results{base + 3};
        kind = mod(note, 256);
        position = floor(note / 256);
        out = struct('value', results{base + 1}, 'std_dev', results{base + 2}, ...
                     'gradient', [results{base + 4:base + width}], 'warnings', {{}}, ...
                     'unavailable', '');
        out = apply_note(out, name, names, kind, position, numel(realnames));
        varargout{o} = out;
    end
end

function [value, deviation] = read_argument(arg, isreal_input, label)
    if isstruct(arg)
        if ~isreal_input
            error('ricemath:activity:invalid_input', ...
                  '%s is a whole number and takes no std_dev', label);
        end
        if ~isscalar(arg)
            error('ricemath:activity:invalid_input', ...
                  'an array of structs is not in scope: %s must be a scalar struct', label);
        end
        if ~isfield(arg, 'value') || ~isfield(arg, 'std_dev')
            error('ricemath:activity:invalid_input', ...
                  '%s needs the fields value and std_dev', label);
        end
        value = arg.value;
        deviation = arg.std_dev;
    else
        value = arg;
        deviation = 0;
    end
    if ~isnumeric(value) || ~isscalar(value) || ~isnumeric(deviation) || ~isscalar(deviation)
        error('ricemath:activity:invalid_input', '%s must be a real scalar', label);
    end
    if ~isfinite(deviation) || deviation < 0
        error('ricemath:activity:bad_std_dev', ...
              'std_dev of %s must be finite and not negative', label);
    end
end

function out = apply_note(out, name, names, kind, position, count)
    if kind == 1
        text = sprintf('%s: input %s is within 2 standard deviations of its limit', ...
                       name, names{position});
        out.warnings = {text};
        warning('ricemath:activity:near_limit', '%s', text);
    elseif kind == 2
        out.unavailable = sprintf('the formula changes its rule near input %s', ...
                                  names{position});
        out.gradient = nan(1, count);
    end
end
