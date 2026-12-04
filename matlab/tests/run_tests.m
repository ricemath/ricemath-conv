function failures = run_tests()
    % RUN_TESTS Run every Octave test block and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice

    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        [passed, total] = test(fullfile(files(index).folder, files(index).name), 'quiet');
        fprintf('%s: %d/%d tests passed\n', files(index).name, passed, total);
        failures = failures + total - passed;
        if total == 0
            failures = failures + 1;
        end
    end
end
