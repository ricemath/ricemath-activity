function failures = run_tests()
    % RUN_TESTS Run the %!test blocks of every test_*.m file in this folder.
    %   failures = run_tests()
    %
    % Outputs:
    %   failures: number of failed blocks; use exit(run_tests()) in a script.
    % Errors: none.
    %
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        [passed, total] = test(name, 'quiet');
        printf('%s: %d of %d passed\n', name, passed, total);
        failures = failures + (total - passed);
    end
    if isempty(files)
        failures = 1;
    end
end
