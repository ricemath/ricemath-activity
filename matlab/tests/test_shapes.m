function test_shapes()
    % TEST_SHAPES Slice, buffer and callback wrapper tests, run with test().
    % Copyright (c) 2026 Kevin J. Rice
    error('ricemath:test', 'run this file with test()');
end

%!function [names, models] = cases()
%!  interaction = struct('n', 2, 'a', [0 .2 .4 0], 'b', [], 'e', [], 'f', []);
%!  nrtl = struct('tau', interaction, 'alpha', [0 .3 .3 0]);
%!  uniquac = struct('tau', interaction, 'r', [1 2], 'q', [1.2 1.8]);
%!  regular = struct('v', [.0001 .0002], 'delta', [10000 15000]);
%!  groups = struct('n', 2, 'm', 2, 'r', [1 2], 'q', [1.2 1.8], ...
%!                  'main', [0 1], 'nu', [1 0 0 1]);
%!  unifac = struct('groups', groups, 'psi', interaction);
%!  names = { ...
%!    'wilson_ln_gamma', 'wilson_gibbs_excess', 'nrtl_ln_gamma', ...
%!    'nrtl_gibbs_excess', 'uniquac_ln_gamma', 'uniquac_gibbs_excess', ...
%!    'regular_ln_gamma', 'regular_gibbs_excess', 'regular_flory_huggins_ln_gamma', ...
%!    'regular_flory_huggins_gibbs_excess', 'unifac_ln_gamma', 'unifac_gibbs_excess', ...
%!    'unifac_dortmund_ln_gamma', 'unifac_dortmund_gibbs_excess', 'nrtl_ln_gamma_dn', ...
%!    'regular_ln_gamma_dn', 'regular_flory_huggins_ln_gamma_dn', 'uniquac_ln_gamma_dn', ...
%!    'bubble_pressure', 'dew_pressure'};
%!  models = { ...
%!    interaction, interaction, nrtl, ...
%!    nrtl, uniquac, uniquac, ...
%!    regular, regular, regular, ...
%!    regular, unifac, unifac, ...
%!    unifac, unifac, nrtl, ...
%!    regular, regular, uniquac, ...
%!    [], []};
%!endfunction

%!test
%! % Expected hex bits from one run of each Rust function through its C export,
%! % using the invented inputs in cases(), t=300, x=[.3 .7], psat=[2 3], ideal callback.
%! expected = { ...
%!   ['BFD415E7C0F561DC'; 'BFB09BB692FBC400']; ... % wilson_ln_gamma
%!   ['BFC1DD3E273825B4']; ... % wilson_gibbs_excess
%!   ['3FD1C165A87DCA0D'; '3FABBF02C18D33BB']; ... % nrtl_ln_gamma
%!   ['3FBF0487C121F7C2']; ... % nrtl_gibbs_excess
%!   ['BFDC1A78F80A09AA'; 'BFAA4F7F4626A1BB']; ... % uniquac_ln_gamma
%!   ['BFC5776541199552']; ... % uniquac_gibbs_excess
%!   ['3FE5C06E00C6161C'; '3FAFF62EB2C50683']; ... % regular_ln_gamma
%!   ['3FCFB1FF60369545']; ... % regular_gibbs_excess
%!   ['3FE1F2B314DE99B9'; '3FA8D182B6C3B203']; ... % regular_flory_huggins_ln_gamma
%!   ['3FC9E180F906F7A6']; ... % regular_flory_huggins_gibbs_excess
%!   ['BFDC1A78F80A099E'; 'BFAA4F7F4626A18E']; ... % unifac_ln_gamma
%!   ['BFC577654119953E']; ... % unifac_gibbs_excess
%!   ['BFD8CAA785C36921'; 'BFA7AA11A3F25532']; ... % unifac_dortmund_ln_gamma
%!   ['BFC3042799BFA796']; ... % unifac_dortmund_gibbs_excess
%!   ['BFE2807C06D4BFA7'; '3FCFB7B00BB5DAD6'; '3FCFB7B00BB5DAD5'; 'BFBB2FBB77C0726E']; ...
%!   ['BFE9971800E90AF4'; '3FD5EF39255A0971'; '3FD5EF39255A0971'; 'BFC2CD0C69289A6B']; ...
%!   ['BFE42A2384E57FE2'; '3FD148B0BB0DDB60'; '3FD148B0BB0DDB60'; 'BFBDA12EF7857824']; ...
%!   ['3FE3FB53F9F201FA'; 'BFD120911F61B882'; 'BFD120911F61B87E'; '3FBD5C667EF0AA4F']; ...
%!   ['4005999999999999'; '3FCC71C71C71C71D'; '3FE8E38E38E38E38']; ... % bubble_pressure
%!   ['4004DE9BD37A6F4E'; '3FD90B21642C8591'; '3FE37A6F4DE9BD37']; ... % dew_pressure
%! };
%! [names, models] = cases();
%! for k = 1:numel(names)
%!   fn = str2func(['ricemath.activity.' names{k}]);
%!   if isempty(models{k})
%!     [p, fractions] = fn([2 3], [.3 .7], @(x) zeros(size(x)));
%!     actual = [p; fractions];
%!     small = fn(single([2 3]), [.3 .7], @(x) zeros(size(x)));
%!     assert(size(fractions), [2 1]);
%!   else
%!     actual = fn(models{k}, 300, [.3 .7]);
%!     assert(size(actual, 2), 1);
%!     small = fn(models{k}, single(300), [.3 .7]);
%!   end
%!   assert(upper(num2hex(actual)), expected{k});
%!   assert(class(small), 'single');
%! end

%!test
%! [names, models] = cases();
%! for k = 1:numel(names)
%!   fn = str2func(['ricemath.activity.' names{k}]);
%!   id = '';
%!   try
%!     if isempty(models{k})
%!       fn([2 3], 1, @(x) zeros(size(x)));
%!     else
%!       fn(models{k}, 300, 1);
%!     end
%!   catch err
%!     id = err.identifier;
%!   end_try_catch
%!   assert(id, 'ricemath:activity:invalid_input');
%! end

%!test
%! for name = {'bubble_pressure', 'dew_pressure'}
%!   fn = str2func(['ricemath.activity.' name{1}]);
%!   id = '';
%!   try
%!     fn([2 3], [.3 .7], @(x) error('user:failure', 'original'));
%!   catch err
%!     id = err.identifier;
%!     assert(err.message, 'original');
%!   end_try_catch
%!   assert(id, 'user:failure');
%! end

%!test
%! for callback = {@(x) 1, @(x) [1i; 0], @(x) ones(2, 2), @(x) sparse([0; 0])}
%!   id = '';
%!   try
%!     ricemath.activity.bubble_pressure([2 3], [.3 .7], callback{1});
%!   catch err
%!     id = err.identifier;
%!   end_try_catch
%!   assert(id, 'ricemath:activity:callback');
%! end
%! assert(ricemath.activity.bubble_pressure(2, 1, @(x) 0), 2);
