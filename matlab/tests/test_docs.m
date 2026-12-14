function test_docs(document)
    % TEST_DOCS Check the script, output lines, and exported function names.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        document = fileread('docs/matlab.md');
    end
    script = fileread('matlab/examples/example.m');
    code = regexp(document, '```matlab\n([\s\S]*?)```', 'tokens');
    assert(any(cellfun(@(block) strcmp(block{1}, script), code)), ...
           'Document MATLAB block differs from matlab/examples/example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(document, [marker, '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(expected), 'Missing example output block');
    actual = evalc(script);
    want = strsplit(expected{1}, sprintf('\n'));
    got = strsplit(actual, sprintf('\n'));
    assert(numel(want) == numel(got), 'Example output line count differs');
    for index = 1:numel(want)
        assert(strcmp(want{index}, got{index}), ...
               'Example output line %d: expected <%s>, got <%s>', ...
               index, want{index}, got{index});
    end
    pattern = '```matlab\n([\s\S]*?)```\n\nPrinted:\n\n```text\n([\s\S]*?)```';
    pairs = regexp(document, pattern, 'tokens');
    assert(numel(pairs) >= 32, 'Expected an example for each function');
    for index = 1:numel(pairs)
        shown = evalc(pairs{index}{1});
        assert(strcmp(shown, pairs{index}{2}), ...
               'Page example %d: expected <%s>, got <%s>', index, pairs{index}{2}, shown);
    end
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0);
    for name = strsplit(strtrim(names), sprintf('\n'))
        assert(~isempty(strfind(document, ['ricemath.conv.', name{1}, '('])), ...
               'Missing API function %s', name{1});
    end
end

%!test
%! % Given the document, when the example runs, then code, output and API agree.
%! test_docs();
%!test
%! % Given an altered page example, when checked, then the failure names that example.
%! document = fileread('docs/matlab.md');
%! document = strrep(document, '[0.5 1.25 2 2.75 1]', '[9 9 9 9 9]');
%! try
%!     test_docs(document);
%!     error('test:missing', 'Expected documentation failure');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'Page example')));
%! end
%!test
%! % Given an altered output line, when checked, then the failure names that line.
%! document = fileread('docs/matlab.md');
%! document = strrep(document, 'version 0.1.1', 'version changed');
%! try
%!     test_docs(document);
%!     error('test:missing', 'Expected documentation failure');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'Example output line 1:')));
%! end
