function failures = run_tests()
    % RUN_TESTS Run the MATLAB/Octave binding tests and count failures.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        [passed, total] = test(fullfile(files(index).folder, files(index).name), 'verbose');
        failures = failures + total - passed + (total == 0);
    end
end
