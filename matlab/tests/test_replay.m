function test_replay()
    % TEST_REPLAY Replay native R records through every public wrapper.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_ACTIVITY_RESULTS');
    assert(~isempty(path), 'RICEMATH_ACTIVITY_RESULTS must name the native results file');
    lines = strsplit(strtrim(fileread(path)), char(10));
    names = ricemath_activity_mex('functions');
    % The uncertain gateway names come first in the table; test_uncertain.m checks them.
    names = names(cellfun(@isempty, regexp(names, '_u$')));
    seen = false(size(names));
    differences = {};
    rows = 0;
    last = -1;
    for k = 1:numel(lines)
        if strncmp(lines{k}, 'END ', 4)
            assert(last == -1 && k == numel(lines), 'invalid END record');
            last = str2double(lines{k}(5:end));
            continue
        end
        f = strsplit(lines{k}, char(9));
        assert(numel(f) == 8 && strcmp(f{1}, 'R'), 'invalid R record');
        index = str2double(f{3}) + 1;
        name = names{index};
        seen(index) = true;
        rows = rows + 1;
        try
            replay_row(f, name, index - 1);
        catch err
            differences{end + 1} = sprintf('line %d %s: %s', k, name, err.message);
        end
    end
    fprintf('Octave replay: %d rows, %d functions, %d differences\n', ...
            rows, sum(seen), numel(differences));
    for k = 1:min(10, numel(differences))
        fprintf('%s\n', differences{k});
    end
    assert(rows == last, 'row count differs from END');
    derivative_names = replay_derivatives();
    for k = 1:numel(derivative_names)
        seen(strcmp(names, derivative_names{k})) = true;
    end
    % The native records have no electrolyte lines; test_electrolyte.m checks those.
    wired = cellfun(@isempty, regexp(names, '^(dhll|edh|davies|pitzer)_'));
    missing = strjoin(names(wired & ~seen), ' ');
    assert(all(seen(wired)), ['a bound function has no replay line: ' missing]);
    assert(isempty(differences), 'native replay differs');
end

function replay_row(f, name, number)
    % Decode f64 wire slots, retaining integer slots before conversion to single.
    args = decode_args(number, from_hex(f{5}), strcmp(f{2}, 'f32'));
    count = 1 + any(number == [0 2 19 21 27 28]);
    result = cell(1, count + 1);
    fn = str2func(['ricemath.activity.' name]);
    [result{:}] = fn(args{:});
    err = result{end};
    status = 0;
    field = '-';
    if ~isempty(err)
        status = mod(err.status, 256);
        check_error(err, number);
        if ~isempty(err.field)
            field = err.field;
        end
        assert(all(cellfun(@isempty, result(1:count))));
    end
    assert(status, str2double(f{7}));
    assert(field, f{8});
    actual = double(vertcat(result{1:count}));
    expected = from_hex(f{6});
    assert(typecast(actual(:), 'uint64'), typecast(expected(:), 'uint64'));
end

function check_error(err, number)
    % The native record holds the core kind; the C code also identifies its parameter.
    kinds = {'invalid_input', 'no_value', 'not_converged'};
    kind = mod(err.status, 256);
    assert(err.kind_name, kinds{kind});
    expected = kind;
    fields = {'status'; 'kind_name'; 'field'; 'reason'; 'message'};
    if kind == 1
        position = 0;
        if any(number == [0:3 19:22])
            position = find(strcmp(err.field, {'a12', 'a21', 'x1'})) - 1;
        elseif number >= 27
            position = 2 * any(strcmp(err.field, {'x', 'y'}));
        elseif strcmp(err.field, 't')
            position = 1;
        elseif strcmp(err.field, 'x')
            position = 2;
        end
        expected = kind + 256 * (position + 1);
        assert(err.message, sprintf('invalid input %s: %s', err.field, err.reason));
    elseif kind == 2
        assert(err.message, ['no value: ' err.reason]);
    else
        fields{end + 1} = 'found';
        assert(isa(err.found, 'uint64'));
        assert(err.message, sprintf('not converged after %.17g steps', double(err.found)));
    end
    assert(err.status, expected);
    assert(sort(fieldnames(err)), sort(fields));
end

function values = from_hex(text)
    % A dash denotes no values; num2hex/hex2num preserve NaN payloads.
    if strcmp(text, '-')
        values = [];
    else
        values = hex2num(char(strsplit(text, ',')));
    end
end

function args = decode_args(number, slots, small)
    % Mirror the documented wire layout, without any model equations.
    pos = 1;
    if any(number == [0:3 19:22])
        args = {Real_Value(slots(1)), Real_Value(slots(2)), Real_Value(slots(3))};
    elseif number == 18
        args = num2cell(slots);
    elseif number >= 27
        psat = Vector();
        x = Vector();
        args = {psat, x, @(v) NaN(size(v))};
    else
        model = Model_Args(number);
        t = Real_Value(slots(pos));
        args = {model, t, Real_Value(slots(pos + 1:end))};
    end

    function out = Real_Value(in)
        out = in;
        if small
            out = single(in);
        end
    end

    function out = Vector()
        count = slots(pos);
        pos = pos + 1;
        out = Real_Value(slots(pos:pos + count - 1));
        pos = pos + count;
    end

    function out = Interaction()
        out = struct('n', slots(pos));
        pos = pos + 1;
        for key = {'a', 'b', 'e', 'f'}
            out.(key{1}) = Vector();
        end
    end

    function out = Model_Args(id)
        if any(id == [8 9 26])
            out = struct('r', Vector(), 'q', Vector(), 'tau', Interaction());
        elseif any(id == [10:13 24 25])
            out = struct('v', Vector(), 'delta', Vector());
        elseif any(id == 14:17)
            groups = struct('n', slots(pos), 'm', slots(pos + 1));
            pos = pos + 2;
            for key = {'r', 'q', 'main', 'nu'}
                groups.(key{1}) = Vector();
            end
            out = struct('groups', groups, 'psi', Interaction());
        else
            out = Interaction();
            if any(id == [6 7 23])
                out = struct('tau', out, 'alpha', Vector());
            end
        end
    end

end

%!test
%! % Given native results, every R record has equal status, result bits and field.
%! test_replay();
%!test
%! % Given no results path, replay fails with a message naming the variable.
%! saved = getenv('RICEMATH_ACTIVITY_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_ACTIVITY_RESULTS', '');
%!   caught = false;
%!   try
%!     test_replay();
%!   catch err
%!     caught = true;
%!     assert(~isempty(strfind(err.message, 'RICEMATH_ACTIVITY_RESULTS')));
%!   end
%!   assert(caught);
%! unwind_protect_cleanup
%!   setenv('RICEMATH_ACTIVITY_RESULTS', saved);
%! end_unwind_protect

function names = replay_derivatives()
    % Check the new analytic APIs against independent references in both types.
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    cases = struct();
    lines = strsplit(fileread(fullfile(root, 'tests', 'fixtures', 'cases.tsv')), char(10));
    for k = 1:numel(lines)
        if isempty(lines{k}) || lines{k}(1) == '#' || strncmp(lines{k}, 'case', 4)
            continue
        end
        row = strsplit(lines{k}, char(9));
        values = [];
        if ~strcmp(row{3}, '-')
            values = str2double(strsplit(row{3}, ','));
        end
        cases.(['c' row{1}]).(row{2}) = values;
    end
    names = {};
    for file = {'derivatives_t', 'derivatives_n'}
        path = fullfile(root, 'tests', 'data', [file{1} '.tsv']);
        lines = strsplit(fileread(path), char(10));
        for k = 1:numel(lines)
            if isempty(lines{k}) || lines{k}(1) == '#' || strncmp(lines{k}, 'function', 8)
                continue
            end
            row = strsplit(lines{k}, char(9));
            c = cases.(['c' row{2}]);
            for small = 0:1
                kind = 'double';
                if small
                    kind = 'single';
                end
                check_derivative(c, row, kind);
            end
            names{end + 1} = row{1};
        end
    end
    names = unique(names);
    assert(numel(names) == 7);
    names = [names, replay_unifac_derivatives(root, cases)];
    fprintf('Octave derivatives: seven APIs, both types, references and errors PASS\n');
end

function names = replay_unifac_derivatives(root, cases)
    % Check the UNIFAC derivative and enthalpy rows in both types, with one invalid input each.
    names = {};
    lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'unifac_derivatives.tsv')), char(10));
    for k = 1:numel(lines)
        if isempty(lines{k}) || lines{k}(1) == '#' || strncmp(lines{k}, 'function', 8)
            continue
        end
        row = strsplit(lines{k}, char(9));
        c = cases.(['c' row{2}]);
        for small = 0:1
            kind = 'double';
            if small
                kind = 'single';
            end
            check_unifac_derivative(c, row, kind);
        end
        names{end + 1} = row{1};
    end
    names = unique(names);
    assert(numel(names) == 6);
    % The work lengths are 7 * g and 6 * g by the Rust documentation.
    for g = [1 5 12]
        assert(ricemath.activity.unifac_dt_work_len(g) == 7 * g);
        assert(ricemath.activity.unifac_dn_work_len(g) == 6 * g);
    end
    names = [names, {'unifac_dt_work_len', 'unifac_dn_work_len'}];
end

function check_unifac_derivative(c, row, kind)
    % Check one UNIFAC row against its reference and reject a zero temperature.
    groups = struct('n', c.n, 'm', c.m, 'r', cast(c.R, kind), 'q', cast(c.Q, kind), ...
                    'main', c.main, 'nu', cast(c.nu, kind));
    psi = struct('n', c.m, 'a', [], 'b', [], 'e', [], 'f', []);
    for field = {'a', 'b', 'e', 'f'}
        if isfield(c, field{1})
            psi.(field{1}) = cast(c.(field{1}), kind);
        end
    end
    x = cast(str2double(strsplit(row{4}, ',')), kind);
    args = {struct('groups', groups, 'psi', psi), cast(str2double(row{3}), kind), x};
    fn = str2func(['ricemath.activity.' row{1}]);
    actual = fn(args{:});
    want = str2double(strsplit(row{5}, ','));
    bound = str2double(row{6}) * str2double(row{7}) * double(eps(kind));
    assert(numel(actual) == numel(want), row{1});
    assert(all(abs(double(actual(:)) - want(:)) <= bound), row{1});
    args{2} = cast(0, kind);
    caught = false;
    try
        fn(args{:});
    catch err
        caught = strcmp(err.identifier, 'ricemath:activity:invalid_input');
    end
    assert(caught, ['accepted invalid temperature: ' row{1}]);
end

function check_derivative(c, row, kind)
    % Check one independent derivative row and its invalid-temperature path.
    table = struct('n', c.n, 'a', [], 'b', [], 'e', [], 'f', []);
    for field = {'a', 'b', 'e', 'f'}
        if isfield(c, field{1})
            table.(field{1}) = cast(c.(field{1}), kind);
        end
    end
    model = table;
    nrtl = strncmp(row{1}, 'nrtl_', 5);
    if nrtl
        model = struct('tau', table, 'alpha', cast(c.alpha, kind));
    elseif strncmp(row{1}, 'uniquac_', 8)
        model = struct('tau', table, 'r', cast(c.r, kind), 'q', cast(c.q, kind));
    end
    x = cast(str2double(strsplit(row{4}, ',')), kind);
    args = {model, cast(str2double(row{3}), kind), x};
    if nrtl
        args{end + 1} = cast(c.alpha / 1024, kind);
    end
    fn = str2func(['ricemath.activity.' row{1}]);
    actual = fn(args{:});
    want = str2double(strsplit(row{5}, ','));
    bound = str2double(row{6}) * str2double(row{7}) * double(eps(kind));
    assert(numel(actual) == numel(want));
    assert(all(abs(double(actual(:)) - want(:)) <= bound), row{1});
    args{2} = cast(0, kind);
    caught = false;
    try
        fn(args{:});
    catch err
        caught = strcmp(err.identifier, 'ricemath:activity:invalid_input');
    end
    assert(caught, ['accepted invalid temperature: ' row{1}]);
end
