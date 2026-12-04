function test_part1()
    % TEST_PART1 Check scalar calls, broadcast, errors, and generated wrappers.
    % Copyright (c) 2026 Kevin J. Rice

end

%!test
%! % Given Rust results, when called through MEX, then the bits agree.
%! % Expected bits come from one Rust fixture_results run made by the gate.
%! rows = strsplit(fileread(getenv('RICEMATH_CONV_RESULTS')), '\n');
%! checked = {};
%! for row = rows
%!     fields = strsplit(row{1}, sprintf('\t'));
%!     if numel(fields) < 8 || ~strcmp(fields{1}, 'R') || ...
%!             ~any(strcmp(fields{3}, {'output_len', 'fft_len', 'method_cost'})) || ...
%!             ~strcmp(fields{7}, '0')
%!         continue;
%!     end
%!     args = num2cell(hex2num(strsplit(fields{5}, ',')'));
%!     result = feval(['ricemath.conv.', fields{3}], args{:});
%!     expected = hex2num(fields{6});
%!     assert(isequal(typecast(result, 'uint64'), typecast(expected, 'uint64')));
%!     if all(cellfun(@(value) double(single(value)) == value, args))
%!         narrow = cellfun(@single, args, 'UniformOutput', false);
%!         result = feval(['ricemath.conv.', fields{3}], narrow{:});
%!         assert(isequal(typecast(result, 'uint32'), typecast(single(expected), 'uint32')));
%!     end
%!     checked{end + 1} = fields{3};
%! end
%! assert(numel(unique(checked)) == 3);

%!test
%! % Given malformed calls, when dispatched, then validation rejects them.
%! calls = {@() ricemath.conv.fft_len(-1, 2), ...
%!          @() ricemath.conv.fft_len(1.5, 2), ...
%!          @() ricemath.conv.fft_len(Inf, 2), ...
%!          @() ricemath.conv.fft_len(sparse(1), 2), ...
%!          @() ricemath.conv.fft_len(1i, 2), ...
%!          @() ricemath.conv.fft_len(zeros(2), zeros(3)), ...
%!          @() ricemath_conv_mex('fft_len', 1), ...
%!          @() ricemath_conv_mex('missing'), ...
%!          @() ricemath_conv_mex('version', 1)};
%! for call = calls
%!     try
%!         call{1}();
%!         error('test:missing', 'Expected an error');
%!     catch fault
%!         assert(strcmp(fault.identifier, 'ricemath:conv:invalid_input'));
%!     end
%! end
%! assert(isempty(ricemath.conv.fft_len(zeros(0, 3), 2)));
%! assert(isequal(ricemath.conv.output_len(2^53, 1, 0), 2^53));

%!test
%! % Given a stale generated file, when checked, then a diff rejects it.
%! path = 'matlab/generated/stale.m';
%! cleanup = onCleanup(@() delete(path));
%! handle = fopen(path, 'w');
%! assert(handle >= 0);
%! fprintf(handle, '%% stale generated file\n');
%! fclose(handle);
%! [status, output] = system('python3 -I tools/matlab/gen_mex.py --check');
%! assert(status ~= 0);
%! assert(~isempty(strfind(output, '--- stale.m')));
%! clear cleanup;
%! path = 'matlab/generated/+ricemath/+conv/fft_len.m';
%! cleanup = onCleanup(@() system('python3 -I tools/matlab/gen_mex.py'));
%! handle = fopen(path, 'a');
%! fprintf(handle, '%% test edit\n');
%! fclose(handle);
%! [status, output] = system('python3 -I tools/matlab/gen_mex.py --check');
%! assert(status ~= 0 && ~isempty(strfind(output, '--- +ricemath/+conv/fft_len.m')));
%! clear cleanup;

%!test
%! % Given broadcast inputs, when evaluated, then shape and precision survive.
%! result = ricemath.conv.fft_len(single([2; 4]), [1, 2, 3]);
%! assert(isequal(size(result), [2, 3]));
%! assert(isa(result, 'single'));
%! assert(isequal(result, single([2, 4, 4; 4, 8, 8])));
%! % Mixed precision must preserve integer arguments before the C call.
%! assert(isequal(ricemath.conv.fft_len(16777217, single(1)), single(33554432)));
%! result = ricemath_conv_mex('fft_len', 2, single(1));
%! assert(isa(result, 'single') && result == single(2));
%! result = ricemath.conv.fft_len(reshape([2, 4], [1, 1, 2]), [1; 2]);
%! assert(isequal(size(result), [2, 1, 2]));
%! assert(isequal(result, reshape([2, 4, 4, 8], [2, 1, 2])));

%!test
%! % Given invalid mode, when called, then the C error identifier is preserved.
%! try
%!     ricemath.conv.output_len(2, 1, 9);
%!     error('test:missing', 'Expected an error');
%! catch fault
%!     assert(strcmp(fault.identifier, 'ricemath:conv:invalid_input'));
%!     assert(~isempty(strfind(fault.message, 'mode')));
%! end

%!test
%! % Given the manifest, when queried, then version and wrapper names agree.
%! manifest = fileread('Cargo.toml');
%! version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(strcmp(ricemath.conv.version(), version{1}));
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status == 0);
%! names = strsplit(strtrim(names), '\n');
%! assert(isequal(names(:), ricemath_conv_mex('functions')));
%! for name = names
%!     assert(exist(fullfile('matlab/generated/+ricemath/+conv', [name{1}, '.m']), ...
%!                  'file') == 2);
%! end

%!test
%! % Given an empty stale output, when checked, then even it has a diff header.
%! path = 'matlab/generated/stale_empty.m';
%! cleanup = onCleanup(@() delete(path));
%! handle = fopen(path, 'w');
%! assert(handle >= 0);
%! fclose(handle);
%! [status, output] = system('python3 -I tools/matlab/gen_mex.py --check');
%! assert(status ~= 0 && ~isempty(strfind(output, '--- stale_empty.m')));
