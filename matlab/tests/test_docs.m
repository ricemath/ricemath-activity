function test_docs(doc)
    % TEST_DOCS Check the documented script, output lines and public names.
    % Input: doc, Markdown text; omitted to read docs/matlab.md.
    % Errors: an assertion identifies a changed output line.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        doc = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    blocks = regexp(doc, '```matlab\n([\s\S]*?)```', 'tokens');
    assert(any(cellfun(@(b) strcmp(b{1}, fileread(script)), blocks)), ...
           'documented MATLAB block differs from example.m');
    expected = regexp(doc, [marker '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(expected), 'expected output block is missing');
    actual = evalc('eval(fileread(script))');
    want = strsplit(expected{1}, '\n');
    got = strsplit(actual, '\n');
    assert(numel(got) == numel(want), 'example output line count differs');
    for k = 1:numel(want)
        assert(strcmp(got{k}, want{k}), sprintf('example output line %d differs', k));
    end
    check_derivative_examples(doc);
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    quoted = ['''' strrep(generator, '''', '''"''"''') ''''];
    [status, listing] = system(['python3 -I ' quoted ' --list']);
    assert(status == 0, 'could not list the generated API');
    names = [strsplit(strtrim(listing), '\n'), {'version'}];
    for k = 1:numel(names)
        assert(~isempty(strfind(doc, ['`' names{k} '`'])), ...
               ['undocumented function: ' names{k}]);
    end
end

function check_derivative_examples(doc)
    % Execute every new derivative example and compare its displayed output.
    section = regexp(doc, ['## Temperature derivatives and excess enthalpy' ...
                           '([\s\S]*?)## Technical notes'], 'tokens', 'once');
    assert(~isempty(section), 'derivative examples are missing');
    examples = regexp(section{1}, ...
                      '```matlab\n([\s\S]*?)```\s*```text\n([\s\S]*?)```', 'tokens');
    assert(numel(examples) == 7, 'seven derivative examples are required');
    for k = 1:numel(examples)
        actual = evalc(examples{k}{1});
        assert(strcmp(strtrim(actual), strtrim(examples{k}{2})), ...
               'derivative example output differs');
    end
end

%!test
%! % Given the guide, when the example runs, then its source and output match.
%! test_docs();
%!test
%! % Given a changed output, when checked, then the diagnostic names its line.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! broken = strrep(doc, [marker sprintf('\n```text\n')], ...
%!                  [marker sprintf('\n```text\nCHANGED ')]);
%! caught = false;
%! try
%!   test_docs(broken);
%! catch err
%!   caught = true;
%!   assert(~isempty(strfind(err.message, 'output line 1 differs')));
%! end
%! assert(caught);
