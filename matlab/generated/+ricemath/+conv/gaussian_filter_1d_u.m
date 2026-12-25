function [result, err] = gaussian_filter_1d_u(x, sigma, order, truncate, edge, cval, std_dev)
% GAUSSIAN_FILTER_1D_U Call the C gaussian_filter_1d_u function.
%   result = ricemath.conv.gaussian_filter_1d_u(x, sigma, order, truncate, edge, cval, std_dev)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: independent standard uncertainties in sample units.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'gaussian_filter_1d_u', {x, sigma, order, truncate, edge, cval, std_dev});
end
