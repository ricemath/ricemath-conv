function [result, err] = resample_poly_kaiser(x, up, down, half_width, beta)
% RESAMPLE_POLY_KAISER Call the C resample_poly_kaiser function.
%   result = ricemath.conv.resample_poly_kaiser(x, up, down, half_width, beta)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: the filter buffer receives the designed filter.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'resample_poly_kaiser', {x, up, down, half_width, beta});
end
