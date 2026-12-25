function [result, err] = savgol_filter_u(x, window, degree, deriv, delta, edge, cval, std_dev)
% SAVGOL_FILTER_U Call the C savgol_filter_u function.
%   result = ricemath.conv.savgol_filter_u(x, window, degree, deriv, delta, edge, cval, std_dev)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: independent standard uncertainties in sample units.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'savgol_filter_u', {x, window, degree, deriv, delta, edge, cval, std_dev});
end
