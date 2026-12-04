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
%! % Given a singular model, both forms report NoValue without stale details.
%! [a, err] = ricemath.activity.van_laar_gibbs_excess(realmax, realmax, 0.3);
%! assert(isempty(a));
%! assert(err.status, 2);
%! assert(err.kind_name, 'no_value');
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
