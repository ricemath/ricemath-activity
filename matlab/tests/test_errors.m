% TEST_ERRORS Error forms preserve the C status and Rust Display message.
% Copyright (c) 2026 Kevin J. Rice
%!test
%! % Given invalid binary input, both forms retain the same error and detail.
%! [a, b, err] = ricemath.activity.margules_ln_gamma(NaN, 1, 0.5);
%! assert(isempty(a) && isempty(b));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'a12');
%! assert(err.reason, 'must be finite');
%! assert(err.message, 'invalid input a12: must be finite');
%! caught = false;
%! try
%!   ricemath.activity.margules_ln_gamma(NaN, 1, 0.5);
%! catch ex
%!   caught = true;
%!   assert(ex.identifier, 'ricemath:activity:invalid_input');
%!   assert(ex.message, err.message);
%! end
%! assert(caught);
%!test
%! % Given overflowing arithmetic, both forms report NoValue without stale details.
%! [a, err] = ricemath.activity.van_laar_gibbs_excess(realmax, realmax, 0.3);
%! assert(isempty(a));
%! assert(err.status, 2);
%! assert(err.kind_name, 'no_value');
%! assert(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'field'; 'reason'; 'message'}));
%! assert(strncmp(err.message, 'no value: ', 10));
%! caught = false;
%! try
%!   ricemath.activity.van_laar_gibbs_excess(realmax, realmax, 0.3);
%! catch ex
%!   caught = true;
%!   assert(ex.identifier, 'ricemath:activity:no_value');
%!   assert(ex.message, err.message);
%! end
%! assert(caught);
%! [a, err] = ricemath.activity.margules_gibbs_excess(0, 0, 0.5);
%! assert(a, 0);
%! assert(isempty(err));
%!test
%! % Given an oscillating dew iteration, both forms preserve the step count.
%! callback = @(x) [100 * (x(1) - 0.5); 0];
%! [p, x, err] = ricemath.activity.dew_pressure([2 3], [.3 .7], callback);
%! assert(isempty(p) && isempty(x));
%! assert(err.status, 3);
%! assert(err.kind_name, 'not_converged');
%! assert(err.found, uint64(200));
%! assert(err.message, 'not converged after 200 steps');
%! assert(~isfield(err, 'expected'));
%! caught = false;
%! try
%!   ricemath.activity.dew_pressure([2 3], [.3 .7], callback);
%! catch ex
%!   caught = true;
%!   assert(ex.identifier, 'ricemath:activity:not_converged');
%!   assert(ex.message, err.message);
%! end
%! assert(caught);
%!test
%! % Given a later invalid array element, the error form discards partial results.
%! [r, err] = ricemath.activity.margules_gibbs_excess(1, 1, [0.5 NaN]);
%! assert(isempty(r));
%! assert(err.status, 769);
%! assert(err.field, 'x1');
%!test
%! % Given a model error, the two-output form returns its full parameter code.
%! model = struct('n', 2, 'a', [], 'b', [], 'e', [], 'f', []);
%! [r, err] = ricemath.activity.wilson_ln_gamma(model, 0, [.3 .7]);
%! assert(isempty(r));
%! assert(err.status, 513);
%! assert(err.field, 't');
%! assert(err.message, 'invalid input t: must be finite and greater than 0');
%! assert(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'field'; 'reason'; 'message'}));
%! [r, err] = ricemath.activity.wilson_ln_gamma(model, 300, [.3 .7]);
%! assert(r, [0; 0]);
%! assert(isempty(err));
