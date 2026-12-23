function names = test_transforms()
    % TEST_TRANSFORMS Replay newly bound signatures against direct definitions.
    % Copyright (c) 2026 Kevin J. Rice

    names = {};
    bases = {'convolve', 'correlate', 'fftconvolve', 'fftcorrelate', ...
             'oaconvolve', 'oacorrelate', 'circular_convolve', 'circular_correlate'};
    for index = 1:numel(bases)
        args = {[1, 2, 3, 4], [0.5, 0.25], 0.1, 0};
        plain_args = args(1:2);
        if index <= 6
            args{end + 1} = 0;
            plain_args{end + 1} = 0;
        end
        name = [bases{index}, '_u'];
        result = feval(['ricemath.conv.', name], args{:});
        plain = feval(['ricemath.conv.', bases{index}], plain_args{:});
        assert(isequal(result.values, plain));
        assert(all(result.std_dev >= 0));
        names{end + 1} = name;
    end
    assert(ricemath.conv.u_work_len(4, 2, 0), 17);
    names{end + 1} = 'u_work_len';
    y = [1, 2, 4, 2];
    k = [1, 0.2];
    for name = {'wiener_deconvolve_u', 'wiener_deconvolve_nsr_u'}
        parameter = 10;
        if strcmp(name{1}, 'wiener_deconvolve_nsr_u')
            parameter = ones(size(y)) / 10;
        end
        result = feval(['ricemath.conv.', name{1}], y, k, parameter, 0);
        assert(all(result.std_dev == 0));
        names{end + 1} = name{1};
    end
    result = ricemath.conv.tikhonov_gcv_u(y, k, 0.1, 0);
    assert(result.values, ricemath.conv.tikhonov_gcv(y, k, 0.1));
    assert(result.std_dev, 0);
    names{end + 1} = 'tikhonov_gcv_u';
    result = ricemath.conv.tikhonov_lcurve_u(y, k, 0);
    plain = ricemath.conv.tikhonov_lcurve(y, k);
    assert(result.values, plain.values);
    assert(result.lambda, plain.lambda);
    names(end + 1:end + 2) = {'tikhonov_lcurve', 'tikhonov_lcurve_u'};
    shape = [1, 1, 4];
    kernel_shape = [1, 1, 2];
    assert(ricemath.conv.output_len_3d(shape, kernel_shape, 0), 5);
    assert(ricemath.conv.u3_work_len(shape, kernel_shape, 0), 17);
    result = ricemath.conv.convolve_3d_u(y, shape, k, kernel_shape, 0, 0, 0);
    assert(result.values, ricemath.conv.convolve(y, k, 0));
    assert(result.values, ricemath.conv.convolve_3d(y, shape, k, kernel_shape, 0));
    assert(ricemath.conv.circular_convolve_3d(y, shape, k, kernel_shape), ...
           ricemath.conv.circular_convolve(y, k));
    names(end + 1:end + 5) = {'output_len_3d', 'u3_work_len', ...
                              'convolve_3d', 'convolve_3d_u', 'circular_convolve_3d'};
    assert(ricemath.conv.exact_scratch_len(2, 1) > 0);
    result = ricemath.conv.convolve_exact(int64([2, 3]), int64(2));
    assert(result.lo, uint64([4; 6]));
    assert(result.hi, int64([0; 0]));
    names(end + 1:end + 2) = {'exact_scratch_len', 'convolve_exact'};
end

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
%!   variance = zeros(numel(x) + numel(k) - 1, 1);
%!   for i = 1:numel(x)
%!     for j = 1:numel(k)
%!       variance(i + j - 1) = variance(i + j - 1) + (0.1 * double(k(j)))^2;
%!     end
%!   end
%!   assert(double(result.std_dev), sqrt(variance), 1e-7);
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
