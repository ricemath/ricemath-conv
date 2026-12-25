function test_shapes()
    % TEST_SHAPES Check slice wrappers against a native Rust replay.
    % Copyright (c) 2026 Kevin J. Rice

end

%!test
%! % Given native Rust bits, when slices cross MEX, then output bits agree.
%! % Expected bits come from one Rust fixture_results run made by the gate.
%! rows = strsplit(fileread(getenv('RICEMATH_CONV_RESULTS')), '\n');
%! seen = {};
%! for row = rows
%!     f = strsplit(row{1}, sprintf('\t'));
%!     if numel(f) < 8 || ~strcmp(f{1}, 'R') || ~strcmp(f{7}, '0') || ...
%!             strcmp(f{5}, '-') || strcmp(f{6}, '-')
%!         continue;
%!     end
%!     a = hex2num(strsplit(f{5}, ',')');
%!     name = f{3};
%!     key = [name, f{2}];
%!     if any(strcmp(seen, key))
%!         continue;
%!     end
%!     if ~isempty(strfind(name, '_axis'))
%!         args = {a(6:5+a(5)), a(1:2), a(3), a(6+a(5):end), a(4)};
%!     elseif ~isempty(strfind(name, '_batch'))
%!         args = {a(4:3+a(2)), a(4+a(2):3+a(2)+a(3)), a(4+a(2)+a(3):end), a(1)};
%!     elseif ~isempty(strfind(name, '_2d'))
%!         args = {a(4:3+a(3)), a(1), a(4+a(3):end), a(2)};
%!     elseif strcmp(name, 'wiener_deconvolve_nsr')
%!         args = {a(3:2+a(1)), a(3+a(1):2+a(1)+a(2)), a(3+a(1)+a(2):end)};
%!     elseif any(strcmp(name, {'circular_convolve', 'circular_correlate', 'direct_fir'}))
%!         args = {a(2:1+a(1)), a(2+a(1):end)};
%!     elseif any(strcmp(name, {'convolve', 'correlate', 'fftconvolve', 'fftcorrelate', ...
%!             'oaconvolve', 'oacorrelate', 'convolve_auto', 'correlate_auto', ...
%!             'overlap_save', 'wiener_deconvolve', 'tikhonov_gcv', 'richardson_lucy'}))
%!         args = {a(3:2+a(2)), a(3+a(2):end), a(1)};
%!     else
%!         continue;
%!     end
%!     if strcmp(f{2}, 'f32')
%!         args = cellfun(@single, args, 'UniformOutput', false);
%!     end
%!     try
%!         result = feval(['ricemath.conv.', name], args{:});
%!     catch fault
%!         error('test:replay', '%s %s: %s', name, f{4}, fault.message);
%!     end
%!     expected = hex2num(strsplit(f{6}, ',')');
%!     if strcmp(f{2}, 'f32')
%!         assert(isequal(typecast(result, 'uint32'), typecast(single(expected), 'uint32')));
%!     else
%!         assert(isequal(typecast(result, 'uint64'), typecast(expected, 'uint64')));
%!     end
%!     assert(isequal(size(result), [numel(expected), 1]));
%!     row_args = cellfun(@transpose, args, 'UniformOutput', false);
%!     assert(isequaln(feval(['ricemath.conv.', name], row_args{:}), result));
%!     if strcmp(f{2}, 'f32')
%!         row_args{1} = double(row_args{1});
%!         assert(isequaln(feval(['ricemath.conv.', name], row_args{:}), result));
%!     end
%!     args{1} = [];
%!     try
%!         feval(['ricemath.conv.', name], args{:});
%!         error('test:missing', 'Expected a length error');
%!     catch fault
%!         assert(strcmp(fault.identifier, 'ricemath:conv:invalid_input'));
%!     end
%!     seen{end + 1} = key;
%! end
%! assert(numel(unique(seen)) == 44);

%!test
%! % Given a bad length, when called, then the wrapper preserves its identifier.
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! prefixes = {'basel', 'find_', 'peak_', 'noise'};
%! names = strsplit(strtrim(skipped), "\n");
%! assert(status == 0 && all(cellfun(@(n) any(strncmp(n, prefixes, 5)), names)));
%! calls = {@() ricemath.conv.convolve(ones(2), 1, 0), ...
%!          @() ricemath.conv.convolve(1i, 1, 0), ...
%!          @() ricemath.conv.convolve(sparse(1), 1, 0), ...
%!          @() ricemath.conv.convolve(1, 1, [0, 0]), ...
%!          @() ricemath.conv.convolve_batch(1, 0.5, 1, 0), ...
%!          @() ricemath.conv.convolve_axis(1, [1, 1, 1], 0, 1, 0), ...
%!          @() ricemath.conv.convolve_axis(1, [1, 1], 2, 1, 0), ...
%!          @() ricemath.conv.wiener_deconvolve_nsr([1, 2], 1, []), ...
%!          @() ricemath_conv_mex('convolve', 1, 1)};
%! for call = calls
%!     try
%!         call{1}();
%!         error('test:missing', 'Expected an error');
%!     catch fault
%!         assert(strcmp(fault.identifier, 'ricemath:conv:invalid_input'));
%!     end
%! end
