function test_pkg()
    % TEST_PKG Build and load a package using only temporary package state.
    % Errors: assertions or pkg errors on a failed package round trip.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    saved_path = path();
    [prefix, archprefix] = pkg('prefix');
    list = pkg('local_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore(folder, saved_path, prefix, archprefix, list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(folder, 'build'), which('ricemath_activity_mex'));
    assert(exist(archive, 'file') == 2);
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fileparts(which('ricemath_activity_mex')));
    clear ricemath_activity_mex ricemath_activity_call
    pkg('load', 'ricemath-activity');
    location = which('ricemath_activity_mex');
    assert(strncmp(location, folder, numel(folder)));
    assert(ricemath.activity.margules_gibbs_excess(1, 1, 0.5), 0.25);
    pkg('unload', 'ricemath-activity');
    pkg('uninstall', '-local', 'ricemath-activity');
end

function restore(folder, saved_path, prefix, archprefix, list)
    % Restore process state even after a failed assertion or installation.
    clear ricemath_activity_mex ricemath_activity_call
    pkg('prefix', prefix, archprefix);
    pkg('local_list', list);
    path(saved_path);
    rmdir(folder, 's');
end

%!test
%! % Given a built MEX, when installed in isolation, then the package computes.
%! test_pkg();
