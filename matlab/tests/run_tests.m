function failures = run_tests()
    % RUN_TESTS Run all binding test blocks and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile('matlab', 'tests', 'test_*.m'));
    for index = 1:numel(files)
        [passed, total] = test(fullfile(files(index).folder, files(index).name), 'verbose');
        failures = failures + total - passed;
    end
end
