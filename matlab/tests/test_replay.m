function test_replay()
    % TEST_REPLAY Replay native R records through every public wrapper.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_ACTIVITY_RESULTS');
    assert(~isempty(path), 'RICEMATH_ACTIVITY_RESULTS must name the native results file');
    lines = strsplit(strtrim(fileread(path)), char(10));
    names = ricemath_activity_mex('functions');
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
    assert(all(seen), 'a bound function has no replay line');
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
        args = {real_value(slots(1)), real_value(slots(2)), real_value(slots(3))};
    elseif number == 18
        args = num2cell(slots);
    elseif number >= 27
        psat = vector();
        x = vector();
        args = {psat, x, @(v) NaN(size(v))};
    else
        model = model_args(number);
        t = real_value(slots(pos));
        args = {model, t, real_value(slots(pos + 1:end))};
    end

    function out = real_value(in)
        out = in;
        if small
            out = single(in);
        end
    end

    function out = vector()
        count = slots(pos);
        pos = pos + 1;
        out = real_value(slots(pos:pos + count - 1));
        pos = pos + count;
    end

    function out = interaction()
        out = struct('n', slots(pos));
        pos = pos + 1;
        for key = {'a', 'b', 'e', 'f'}
            out.(key{1}) = vector();
        end
    end

    function out = model_args(id)
        if any(id == [8 9 26])
            out = struct('r', vector(), 'q', vector(), 'tau', interaction());
        elseif any(id == [10:13 24 25])
            out = struct('v', vector(), 'delta', vector());
        elseif any(id == 14:17)
            groups = struct('n', slots(pos), 'm', slots(pos + 1));
            pos = pos + 2;
            for key = {'r', 'q', 'main', 'nu'}
                groups.(key{1}) = vector();
            end
            out = struct('groups', groups, 'psi', interaction());
        else
            out = interaction();
            if any(id == [6 7 23])
                out = struct('tau', out, 'alpha', vector());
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
