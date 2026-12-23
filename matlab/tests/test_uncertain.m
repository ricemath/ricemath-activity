function test_uncertain()
    % TEST_UNCERTAIN Octave tests of the uncertain calls against tests/data/uncertain_reference.tsv.
    %   test test_uncertain
    %
    % Run by run_tests.m.
    % Errors: none.
    %
    % Copyright (c) 2026 Kevin J. Rice
    error('ricemath:test', 'run this file with test()');
end

%!test
%! % Given each Margules row, when the struct call runs with std_dev 0.01 and 0, then value
%! % has the bits of the plain call and value and gradient agree with the table.
%! root = fullfile(fileparts(which('test_uncertain')), '..', '..');
%! lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'uncertain_reference.tsv')), char(10));
%! checked = 0;
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, char(9), 'CollapseDelimiters', false);
%!   if numel(f) ~= 6 || ~any(strcmp(f{1}, {'margules_ln_gamma', 'margules_gibbs_excess'}))
%!     continue
%!   end
%!   p = str2double(strsplit(f{4}, ','));
%!   g = str2double(strsplit(f{6}, ','));
%!   o = str2double(f{2}) + 1;
%!   for sd = [0.01 0]
%!     a = {struct('value', p(1), 'std_dev', sd), p(2), struct('value', p(3), 'std_dev', sd)};
%!     if strcmp(f{1}, 'margules_ln_gamma')
%!       [r1, r2] = ricemath.activity.margules_ln_gamma(a{:});
%!       [q1, q2] = ricemath.activity.margules_ln_gamma(p(1), p(2), p(3));
%!       rs = {r1, r2};
%!       qs = {q1, q2};
%!       r = rs{o};
%!       q = qs{o};
%!     else
%!       r = ricemath.activity.margules_gibbs_excess(a{:});
%!       q = ricemath.activity.margules_gibbs_excess(p(1), p(2), p(3));
%!     end
%!     assert(r.value == q);
%!     assert(abs(r.value - str2double(f{5})) <= 1e-9 * max(1, abs(r.value)));
%!     assert(max(abs(r.gradient - g)) <= 1e-9 * max(1, max(abs(g))));
%!     checked = checked + 1;
%!   end
%! end
%! assert(checked > 0);

%!error <std_dev>
%! ricemath.activity.margules_gibbs_excess(struct('value', 1.3, 'std_dev', -1), 0.7, 0.35);

%!error <not in scope>
%! ricemath.activity.margules_gibbs_excess(struct('value', {1, 2}, 'std_dev', {0, 0}), 0.7, 0.35);

%!test
%! % Given an exact input, when the call runs, then std_dev is 0; near a limit it warns.
%! r = ricemath.activity.margules_gibbs_excess(struct('value', 1.3, 'std_dev', 0), 0.7, 0.35);
%! assert(r.std_dev == 0);
%! lastwarn('');
%! r = ricemath.activity.margules_gibbs_excess(1.3, 0.7, struct('value', 0.99, 'std_dev', 0.01));
%! assert(~isempty(r.warnings));
%! assert(~isempty(strfind(lastwarn(), 'x1')));
