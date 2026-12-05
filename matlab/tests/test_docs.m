function test_docs()
    % TEST_DOCS Keep the documented script, output, and API coverage checked.
    % Copyright (c) 2026 Kevin J. Rice
    document = fileread('docs/matlab.md');
    script = fileread('matlab/examples/example.m');
    example = regexp(document, '## Example\s+```matlab\n(.*?)```', 'tokens', 'once');
    assert(~isempty(example), 'Missing documented example');
    compare_lines(example{1}, script, 'Example script');
    expected = regexp(document, ...
                      '<!-- expected output of matlab/examples/example.m -->\s+```text\n(.*?)```', ...
                      'tokens', 'once');
    assert(~isempty(expected), 'Missing expected output marker and text block');
    actual = evalc(script);
    compare_lines(expected{1}, actual, 'Example output');
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    for name = strsplit(strtrim(names))
        assert(~isempty(strfind(document, ['ricemath.fluidchannel.', name{1}, '('])), ...
               ['Missing API function: ', name{1}]);
    end
end

function compare_lines(expected, actual, label)
    expected = strsplit(expected, '\n', 'collapsedelimiters', false);
    actual = strsplit(actual, '\n', 'collapsedelimiters', false);
    for index = 1:max(numel(expected), numel(actual))
        assert(index <= numel(expected) && index <= numel(actual), ...
               sprintf('%s line %d: missing or extra line', label, index));
        assert(strcmp(expected{index}, actual{index}), ...
               sprintf('%s line %d: expected "%s", got "%s"', ...
                       label, index, expected{index}, actual{index}));
    end
end

%!test
%! % Given the document, when the example runs, then script, output, and API agree.
%! test_docs();
