% New C signatures preserve values, uncertainties and integer limbs.
% Copyright (c) 2026 Kevin J. Rice

%!test
%! for kind = {'double', 'single'}
%!   x = cast([1, 2, 3, 4], kind{1});
%!   k = cast([0.5, 0.25], kind{1});
%!   names = {'convolve', 'correlate', 'fftconvolve', 'fftcorrelate', ...
%!            'oaconvolve', 'oacorrelate', 'circular_convolve', 'circular_correlate'};
%!   for index = 1:numel(names)
%!     args = {x, k};
%!     if index <= 6
%!       args{end + 1} = 0;
%!     end
%!     plain = feval(['ricemath.conv.', names{index}], args{:});
%!     uncertain = feval(['ricemath.conv.', names{index}], args{:}, 0.1, 0);
%!     assert(isequal(plain, uncertain.values));
%!     assert(all(uncertain.std_dev >= 0));
%!     zero = feval(['ricemath.conv.', names{index}], args{:}, 0, 0);
%!     assert(all(zero.std_dev == 0));
%!   end
%!   result = ricemath.conv.convolve(x, k, 0, 0.1, 0);
%!   expected = 0.1 * sqrt(conv(ones(size(x)), double(k).^2));
%!   assert(double(result.std_dev), expected.', 1e-7);
%! end

%!test
%! for bad = {-1, NaN, Inf, [0, 0]}
%!   [result, err] = ricemath.conv.convolve([1, 2, 3], 1, 0, bad{1}, 0);
%!   assert(isempty(result));
%!   assert(strcmp(err.field, 'std_dev'));
%! end

%!test
%! for mode = 0:2
%!   shape = [1, 1, 3];
%!   kshape = [1, 1, 2];
%!   x = [1, 2, 3];
%!   k = [2, 1];
%!   plain = ricemath.conv.convolve_3d(x, shape, k, kshape, mode);
%!   assert(plain, ricemath.conv.convolve(x, k, mode));
%!   result = ricemath.conv.convolve_3d(x, shape, k, kshape, mode, 0.1, 0);
%!   assert(result.values, plain);
%!   assert(numel(plain), ricemath.conv.output_len_3d(shape, kshape, mode));
%!   assert(ricemath.conv.u3_work_len(shape, kshape, mode) > 0);
%! end
%! assert(ricemath.conv.circular_convolve_3d([1, 2, 3], [1, 1, 3], 1, [1, 1, 1]), [1; 2; 3]);

%!test
%! x = int64([2, -3]);
%! result = ricemath.conv.convolve_exact(x, int64([4, 5]));
%! assert(result.hi, int64([0; -1; -1]));
%! assert(result.lo, [uint64(8); intmax('uint64') - uint64(1); intmax('uint64') - uint64(14)]);
%! big = bitshift(int64(1), 60);
%! result = ricemath.conv.convolve_exact(big, big);
%! assert(result.lo, uint64(0));
%! assert(result.hi, bitshift(int64(1), 56));

%!test
%! y = [1, 2, 4, 2];
%! k = [1, 0.2];
%! plain = ricemath.conv.tikhonov_gcv(y, k, 0.1);
%! result = ricemath.conv.tikhonov_gcv(y, k, 0.1, 0.01);
%! assert(result.values, plain);
%! assert(result.std_dev >= 0);
%! for name = {'wiener_deconvolve', 'wiener_deconvolve_nsr'}
%!   parameter = 10;
%!   if strcmp(name{1}, 'wiener_deconvolve_nsr')
%!     parameter = 0.1 * ones(size(y));
%!   end
%!   plain = feval(['ricemath.conv.', name{1}], y, k, parameter);
%!   result = feval(['ricemath.conv.', name{1}], y, k, parameter, 0);
%!   assert(result.values, plain);
%!   assert(all(result.std_dev == 0));
%! end
%! plain = ricemath.conv.tikhonov_lcurve(y, k);
%! result = ricemath.conv.tikhonov_lcurve(y, k, 0);
%! assert(result.values, plain.values);
%! assert(result.lambda, plain.lambda);
%! assert(all(result.std_dev == 0));
