function test_pkg(isolated)
    % TEST_PKG Build and load a package using only temporary package state.
    % Input: isolated, internal flag for a separate Octave process.
    % Errors: assertions or pkg errors on a failed package round trip.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        folders = {fullfile(root, 'matlab', 'tests'), fullfile(root, 'target', 'matlab')};
        code = sprintf('addpath(''%s'', ''%s''); test_pkg(true);', folders{:});
        quoted = ['''' strrep(code, '''', '''"''"''') ''''];
        status = system(['octave --no-gui --no-window-system --norc --quiet --eval ' quoted]);
        assert(status == 0, 'isolated package test failed');
        return
    end
    assert(isolated);
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore(folder));
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(folder, 'build'), which('ricemath_activity_mex'));
    assert(exist(archive, 'file') == 2);
    assert(numel(dir(fullfile(folder, 'build'))) == 3, 'staging folder was left behind');
    unpacked = fullfile(folder, 'unpacked');
    mkdir(unpacked);
    untar(archive, unpacked);
    staged = dir(fullfile(unpacked, 'ricemath-activity-*'));
    package = fullfile(unpacked, staged(1).name);
    description = fileread(fullfile(package, 'DESCRIPTION'));
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    version = regexp(cargo, '(?m)^version = "([^"]+)"', 'tokens', 'once');
    assert(~isempty(strfind(description, ['Version: ' version{1}])));
    assert(~isempty(strfind(description, 'Depends: octave (>= 8.0.0)')));
    for licence = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package, licence{1})), fileread(fullfile(root, licence{1})));
    end
    index = fileread(fullfile(package, 'INDEX'));
    assert(~isempty(strfind(index, 'ricemath.activity.wilson_ln_gamma')));
    assert(~isempty(strfind(index, 'ricemath.activity.dew_pressure')));
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fileparts(which('ricemath_activity_mex')));
    clear ricemath_activity_mex;
    pkg('load', 'ricemath-activity');
    location = which('ricemath_activity_mex');
    assert(strncmp(location, folder, numel(folder)));
    assert(ricemath.activity.margules_gibbs_excess(1, 1, 0.5), 0.25);
    pkg('unload', 'ricemath-activity');
    pkg('uninstall', '-local', 'ricemath-activity');
end

function restore(folder)
    % Remove temporary package state on success or failure in the child process.
    clear ricemath_activity_mex ricemath_activity_call;
    rmdir(folder, 's');
end

%!test
%! % Given a built MEX, when installed in isolation, then the package computes.
%! test_pkg();

%!test
%! % Given a tree output path, when building, then reject it before writing.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! saved = path();
%! cleanup = onCleanup(@() path(saved));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! destination = tempname(fullfile(root, 'matlab', 'pkg'));
%! caught = false;
%! try
%!   build_pkg(destination, which('ricemath_activity_mex'));
%! catch err
%!   caught = true;
%!   assert(err.identifier, 'ricemath:activity:invalid_input');
%! end
%! assert(caught);
%! assert(exist(destination, 'dir') == 0);
