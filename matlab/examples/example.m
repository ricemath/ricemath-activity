% EXAMPLE Caller-supplied illustrative parameters; no parameter database.
% Copyright (c) 2026 Kevin J. Rice
lambda = struct('n', 2, 'a', [0 -0.3 0.2 0], 'b', [], 'e', [], 'f', []);
lg = ricemath.activity.wilson_ln_gamma(lambda, 350, [0.4 0.6]);
fprintf('Wilson ln gamma: %.12g %.12g\n', lg(1), lg(2));
ge = ricemath.activity.margules_gibbs_excess(1.2, 0.8, 0.4);
fprintf('Margules gE/(RT): %.12g\n', ge);
regular = struct('v', [8e-5 1.2e-4], 'delta', [15000 18000]);
ge = ricemath.activity.regular_gibbs_excess(regular, 350, [0.4 0.6]);
fprintf('Regular gE/(RT): %.12g\n', ge);
[p, y] = ricemath.activity.bubble_pressure([2 3], [0.4 0.6], @(x) zeros(size(x)));
fprintf('Bubble pressure: %.12g; vapor: %.12g %.12g\n', p, y(1), y(2));
[value, err] = ricemath.activity.wilson_gibbs_excess(lambda, 0, [0.4 0.6]);
fprintf('Error: %.12g %s (%s); empty result: %.12g\n', ...
        err.status, err.kind_name, err.field, isempty(value));
