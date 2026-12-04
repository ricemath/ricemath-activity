function test_errors()
    % TEST_ERRORS Error forms preserve the C status and Rust Display message.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid binary input, both forms retain the same error and detail.
%! [a, b, err] = ricemath.activity.margules_ln_gamma(NaN, 1, 0.5);
%! assert(isempty(a) && isempty(b));
%! assert(err.status, 257);
%! assert(err.kind_name, invalid_input);
%! assert(err.field, a12);
%! assert(err.reason, must
