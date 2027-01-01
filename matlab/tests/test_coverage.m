function test_coverage(page)
    % TEST_COVERAGE Check the technical exclusions against the generated catalogue.
    % Copyright (c) 2026 Kevin J. Rice
    [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
    assert(status, 0);
    names = strsplit(strtrim(skipped));
    coverage = fileread(fullfile('docs', 'language-coverage.md'));
    rows = regexp(coverage, '\| matlab \| ([^|]+) \| ([^|]+) \|', 'tokens');
    exact = rows(~cellfun(@(row) any(row{1} == '*'), rows));
    documented = cellfun(@(row) strtrim(row{1}), exact, 'UniformOutput', false);
    assert(sort(documented), sort(names));
    if nargin == 0
        page = fileread(fullfile('docs', 'matlab.md'));
    end
    declarations = regexp(page, '^Not in this language:([^\n]*)', ...
                          'tokens', 'lineanchors');
    excluded = regexp(strjoin([declarations{:}], ','), '[a-z_0-9]+', 'match');
    assert(all(ismember(names, excluded)), ...
           'The MATLAB page must declare every gateway exclusion');
    guide = fileread(fullfile('matlab', 'README.md'));
    gaps = fileread(fullfile('tools', 'language_gaps', 'matlab.txt'));
    gaps = strsplit(strtrim(gaps), char(10));
    for index = 1:numel(exact)
        name = documented{index};
        reason = strtrim(exact{index}{2});
        assert(~isempty(strfind(reason, 'MEX gateway')));
        assert(isempty(regexpi(reason, 'later|not yet|to do', 'once')));
        assert(~any(strcmp(name, gaps)), 'Documented exclusion remains a gap: %s', name);
        assert(~isempty(strfind(guide, ['`', name, '`'])));
    end
end

%!test
%! % Given skipped C functions, when coverage is checked, then each has a technical reason.
%! test_coverage();

%!test
%! % Given an unrelated page declaration, when checked, then missing exclusions fail.
%! fail("test_coverage('Not in this language: no_such_function')", ...
%!      'The MATLAB page must declare every gateway exclusion');
