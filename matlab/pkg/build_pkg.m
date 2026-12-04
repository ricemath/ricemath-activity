function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package outside the source tree.
    % Inputs: out_dir, destination folder; mex_file, compiled gateway path.
    % Output: archive, absolute path to ricemath-activity-<version>.tar.gz.
    % Errors: file, generator or archive errors; invalid_input for tree output.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = make_absolute_filename(out_dir);
    ancestor = out_dir;
    tail = '';
    while ~exist(ancestor, 'dir')
        [ancestor, leaf] = fileparts(ancestor);
        tail = fullfile(leaf, tail);
    end
    out_dir = fullfile(canonicalize_file_name(ancestor), tail);
    assert(~strcmp(out_dir, root) && ...
           ~strncmp(out_dir, [root filesep], numel(root) + 1), ...
           'ricemath:activity:invalid_input', 'out_dir must be outside the source tree');
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '(?m)^Version: (\S+)', 'tokens', 'once');
    name = ['ricemath-activity-' version{1}];
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    package = fullfile(staging, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), inst);
    copyfile(mex_file, fullfile(inst, ['ricemath_activity_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    quoted = ['''' strrep(generator, '''', '''"''"''') ''''];
    [status, names] = system(['python3 -I ' quoted ' --list']);
    assert(status == 0, 'could not list the generated API');
    entries = strsplit(strtrim(names), '\n');
    index = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index >= 0, 'could not write INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-activity >> Liquid activity coefficients\nModels\n');
    for k = 1:numel(entries)
        fprintf(index, ' ricemath.activity.%s\n', entries{k});
    end
    fprintf(index, ' ricemath.activity.version\n');
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, staging);
end
