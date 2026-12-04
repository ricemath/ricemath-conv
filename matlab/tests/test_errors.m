function test_errors()
    % TEST_ERRORS Check both public error forms and C detail fields.
    % Copyright (c) 2026 Kevin J. Rice

end

%!test
%! % Given invalid mode, when using both forms, then status and Display text agree.
%! [result, err] = ricemath.conv.output_len(2, 1, 9);
%! assert(isempty(result));
%! assert(err.status == 769 && err.position == 2);
%! assert(strcmp(err.kind_name, 'invalid_input'));
%! assert(strcmp(err.field, 'mode') && strcmp(err.reason, 'must be 0, 1 or 2'));
%! assert(strcmp(err.message, 'invalid input mode: must be 0, 1 or 2'));
%! assert(~isfield(err, 'expected'));
%! try
%!     ricemath.conv.output_len(2, 1, 9);
%!     error('test:missing', 'Expected an error');
%! catch fault
%!     assert(strcmp(fault.identifier, ['ricemath:conv:', err.kind_name]));
%!     assert(~isempty(strfind(fault.message, err.message)));
%! end

%!test
%! % Given a core slice failure, when using two outputs, then detail survives.
%! [result, err] = ricemath.conv.convolve([], 1, 0);
%! assert(isempty(result) && strcmp(err.field, 'nx'));
%! assert(strcmp(err.message, ['invalid input nx: ', err.reason]));
%! [result, err] = ricemath.conv.fft_len([2; 4], [1, 2]);
%! assert(isequal(result, [2, 4; 4, 8]) && isempty(err));
%! [result, err] = ricemath.conv.convolve(single(1), single(1), 0);
%! assert(isequal(result, single(1)) && isempty(err));
%! [result, err] = ricemath.conv.version();
%! assert(ischar(result) && isempty(err));

%!test
%! % Given each fixture error kind, when both forms run, then details and text agree.
%! test_replay(true);

%!test
%! % Given length overflow, when both forms run, then no_value preserves its reason.
%! [result, err] = ricemath.conv.wiener_scratch_len(2^63);
%! assert(isempty(result) && err.status == 2 && err.position == -1);
%! assert(strcmp(err.kind_name, 'no_value') && isempty(err.field));
%! assert(strcmp(err.message, ['no value: ', err.reason]));
%! try
%!     ricemath.conv.wiener_scratch_len(2^63);
%!     error('test:missing', 'Expected no value');
%! catch fault
%!     assert(strcmp(fault.identifier, 'ricemath:conv:no_value'));
%!     assert(~isempty(strfind(fault.message, err.message)));
%! end
