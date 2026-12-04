function out = version()
% VERSION Version text of the C library.
%   out = ricemath.activity.version()
%
% Outputs:
%   out: character vector, the crate version
% Errors: none.
%
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_activity_call('version');
end
