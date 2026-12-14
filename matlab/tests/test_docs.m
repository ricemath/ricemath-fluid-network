function test_docs(document)
    % TEST_DOCS Keep the documented script, output, and catalogue checked.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        document = fileread(fullfile('docs', 'matlab.md'));
    end
    script = fileread(fullfile('matlab', 'examples', 'example.m'));
    blocks = regexp(document, '```matlab\n(.*?)```', 'tokens');
    assert(any(cellfun(@(block) strcmp(block{1}, script), blocks)), ...
           'Documented MATLAB block differs from matlab/examples/example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(document, [marker, '\s*```text\n(.*?)```'], 'tokens', 'once');
    assert(~isempty(expected), 'Missing documented example output');
    actual = evalc(script);
    want = strsplit(expected{1}, char(10), 'collapsedelimiters', false);
    got = strsplit(actual, char(10), 'collapsedelimiters', false);
    for index = 1:max(numel(want), numel(got))
        assert(index <= numel(want) && index <= numel(got) && ...
               strcmp(want{index}, got{index}), ...
               'Example output differs at line %d', index);
    end
    % Each function example block runs and its output equals the text block after it.
    pairs = regexp(document, ...
                   '```matlab\nresult = (ricemath[^\n]*)\n([^\n]*)\n```\n\n```text\n(.*?)\n```', ...
                   'tokens');
    assert(numel(pairs) >= 20, 'Too few function examples in the document');
    for index = 1:numel(pairs)
        code = sprintf('result = %s\n%s\n', pairs{index}{1}, pairs{index}{2});
        assert(strcmp(strtrim(evalc(code)), pairs{index}{3}), ...
               'Function example %d differs: %s', index, pairs{index}{1});
    end
    [status, catalogue] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    names = strsplit(strtrim(catalogue));
    for index = 1:numel(names)
        assert(~isempty(strfind(document, ['ricemath.fluidnetwork.', names{index}, '('])), ...
               'Undocumented function: %s', names{index});
    end
end

%!test
%! % Given the document, when the example runs, then code, output and names agree.
%! test_docs();

%!test
%! % Given an altered output line, when checked, then the failure names that line.
%! document = fileread(fullfile('docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! changed = regexprep(document, [marker, '\s*```text\n[^\n]*'], ...
%!                     [marker, char(10), '```text', char(10), 'altered output']);
%! try
%!     test_docs(changed);
%! catch err
%!     assert(~isempty(strfind(err.message, 'Example output differs at line 1')));
%!     return
%! end
%! error('Changed example output was accepted');
