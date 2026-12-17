function test_electrolyte()
    % TEST_ELECTROLYTE Octave tests of the electrolyte functions against the mpmath table.
    %   test test_electrolyte
    %
    % Run by run_tests.m. The table is tests/data/electrolyte.tsv, with the Rust tolerance.
    % Errors: none.
    %
    % Copyright (c) 2026 Kevin J. Rice
    error('ricemath:test', 'run this file with test()');
end

%!test
%! % Given each table row, when its function runs, then it agrees with the Rust tolerance.
%! root = fullfile(fileparts(which('test_electrolyte')), '..', '..');
%! lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'electrolyte.tsv')), char(10));
%! seen = {};
%! for k = 1:numel(lines)
%!   f = strsplit(strtrim(lines{k}), char(9));
%!   if numel(f) ~= 3 || strcmp(f{1}, 'function')
%!     continue
%!   end
%!   args = num2cell(str2double(strsplit(f{2}, ',')));
%!   if numel(args) == 11
%!     args(6) = [];
%!   end
%!   want = str2double(f{3});
%!   got = feval(['ricemath.activity.' f{1}], args{:});
%!   assert(abs(got - want) <= 1e-12 * max(abs(want), 1), lines{k});
%!   seen = union(seen, f(1));
%! end
%! assert(numel(seen), 5);

%!test
%! % Given arrays or single input, when called, then shape and class follow the inputs.
%! i = [0.1 0.2; 0.3 0.4];
%! r = ricemath.activity.davies_ln_gamma(1.17, 1, 1, i);
%! assert(size(r), [2 2]);
%! assert(r(2, 2), ricemath.activity.davies_ln_gamma(1.17, 1, 1, i(2, 2)));
%! assert(class(ricemath.activity.dhll_ln_gamma(single(1.17), 1, 1, 0.1)), 'single');

%!error <invalid input> ricemath.activity.dhll_ln_gamma(0, 1, 1, 0.1)
