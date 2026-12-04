function test_part1()
    % TEST_PART1 Octave tests of the MEX gateway and the generated wrappers (part 1).
    %   test test_part1
    %
    % Run by run_tests.m. The expected bits below come from one run of the Rust C library
    % (rm_activity_margules_ln_gamma, rm_activity_van_laar_gibbs_excess and
    % rm_activity_unifac_work_len with a12 = 0.5, a21 = 0.8, x1 = 0.3 and n = 3, g = 5).
    % Errors: none.
    %
    % Copyright (c) 2026 Kevin J. Rice
    error('ricemath:test', 'run this file with test()');
end

%!function h = hexbits(v)
%!  b = typecast(v, 'uint8');
%!  [~, ~, e] = computer();
%!  if e == 'L'
%!    b = b(end:-1:1);
%!  end
%!  h = reshape(dec2hex(b, 2)', 1, []);
%!endfunction

%!test
%! [g1, g2] = ricemath.activity.margules_ln_gamma(0.5, 0.8, 0.3);
%! assert(hexbits(g1), '3FD5532617C1BDA5');
%! assert(hexbits(g2), '3FA182A9930BE0DF');
%! assert(hexbits(ricemath.activity.van_laar_gibbs_excess(0.5, 0.8, 0.3)), '3FBE498E0FDD62CC');
%! assert(ricemath.activity.unifac_work_len(3, 5), 18);

%!test
%! x1 = reshape(linspace(0.1, 0.9, 6), 2, 3);
%! r = ricemath.activity.margules_stability(0.5, 0.8, x1);
%! assert(size(r), [2 3]);
%! assert(r(2, 3), ricemath.activity.margules_stability(0.5, 0.8, x1(2, 3)));
%! [g1, g2] = ricemath.activity.van_laar_ln_gamma(0.5, 0.8, x1);
%! assert(size(g1), [2 3]);
%! assert(size(g2), [2 3]);

%!test
%! r = ricemath.activity.margules_gibbs_excess(single(0.5), 0.8, 0.3);
%! assert(class(r), 'single');
%! assert(class(ricemath.activity.margules_gibbs_excess(0.5, 0.8, 0.3)), 'double');

%!test
%! id = '';
%! try
%!   ricemath.activity.margules_ln_gamma(0.5, 0.8, 2);
%! catch err
%!   id = err.identifier;
%! end_try_catch
%! assert(id, 'ricemath:activity:invalid_input');

%!test
%! id = '';
%! try
%!   ricemath_activity_call('margules_stability', 0.5, 0.8);
%! catch err
%!   id = err.identifier;
%! end_try_catch
%! assert(id, 'ricemath:activity:invalid_input');

%!test
%! root = fullfile(fileparts(which('test_part1')), '..', '..');
%! text =fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(text, '(?m)^version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.activity.version(), tok{1});

%!test
%! root = fullfile(fileparts(which('test_part1')), '..', '..');
%! generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, out] = system(['python3 -I "', generator, '" --list']);
%! assert(status, 0);
%! list = strsplit(strtrim(out), "\n");
%! assert(numel(list) > 0);
%! for k = 1:numel(list)
%!   file = fullfile(root, 'matlab', 'generated', '+ricemath', '+activity', [list{k}, '.m']);
%!   assert(exist(file, 'file'), 2);
%! end
