function [result, err] = kaiser_lowpass(up, down, half_width, beta)
% KAISER_LOWPASS Call the C kaiser_lowpass function.
%   result = ricemath.conv.kaiser_lowpass(up, down, half_width, beta)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: returns the written filter length.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'kaiser_lowpass', {up, down, half_width, beta});
end
