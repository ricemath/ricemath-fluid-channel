function test_docs(document)
    % TEST_DOCS Keep the documented script, output, and API coverage checked.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        document = fileread('docs/matlab.md');
    end
    script = fileread('matlab/examples/example.m');
    example = regexp(document, '### Get a result\s+[^`]*```matlab\n(.*?)```', 'tokens', 'once');
    assert(~isempty(example), 'Missing documented example');
    compare_lines(example{1}, script, 'Example script');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(document, [marker, '\s+```text\n(.*?)```'], 'tokens', 'once');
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

%!test
%! % Given one changed output line, when checked, then the failure names that line.
%! document = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! changed = strrep(document, [marker, char(10), '```text', char(10)], ...
%!                  [marker, char(10), '```text', char(10), 'changed ']);
%! caught = false;
%! try
%!     test_docs(changed);
%! catch fault
%!     caught = ~isempty(strfind(fault.message, 'Example output line 1:'));
%! end
%! assert(caught, 'Changed output must fail and name line 1');
