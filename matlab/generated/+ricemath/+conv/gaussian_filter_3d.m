function [result, err] = gaussian_filter_3d(x, shape, sigma, order, truncate, edge, cval)
% GAUSSIAN_FILTER_3D Call the C gaussian_filter_3d function.
%   result = ricemath.conv.gaussian_filter_3d(x, shape, sigma, order, truncate, edge, cval)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: `shape` has three `size_t` values; `sigma` three reals; `order` three `size_t` values.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'gaussian_filter_3d', {x, shape, sigma, order, truncate, edge, cval});
end
