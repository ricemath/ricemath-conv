function [result, err] = gaussian_kernel(sigma, order, truncate)
% GAUSSIAN_KERNEL Call the C gaussian_kernel function.
%   result = ricemath.conv.gaussian_kernel(sigma, order, truncate)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: returns the written kernel length.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'gaussian_kernel', {sigma, order, truncate});
end
