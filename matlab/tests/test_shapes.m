function test_shapes()
    % TEST_SHAPES Slice, buffer and callback wrapper tests, run with test().
    % Copyright (c) 2026 Kevin J. Rice
    error('ricemath:test', 'run this file with test()');
end

%!test
%! model = struct('v', [1 1], 'delta', [1 1]);
%! assert(ricemath.activity.regular_ln_gamma(model, 300, [1 1]), [0; 0]);

%!test
%! id = '';
%! try
%!   ricemath.activity.bubble_pressure([1 1], [2 3], @(x) error('user:failure', 'original'));
%! catch err
%!   id = err.identifier;
%! end_try_catch
%! assert(id, 'user:failure');
