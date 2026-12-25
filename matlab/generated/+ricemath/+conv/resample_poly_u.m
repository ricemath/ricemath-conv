function [result, err] = resample_poly_u(x, up, down, h, std_dev)
% RESAMPLE_POLY_U Call the C resample_poly_u function.
%   result = ricemath.conv.resample_poly_u(x, up, down, h, std_dev)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: independent standard uncertainties in sample units.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'resample_poly_u', {x, up, down, h, std_dev});
end
