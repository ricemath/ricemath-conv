function [result, err] = baseline_polynomial(x, y, degree, clips)
% BASELINE_POLYNOMIAL Call the C baseline_polynomial function.
%   result = ricemath.conv.baseline_polynomial(x, y, degree, clips)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: degree 0 to 8; `clips` rounds of clipping; returns the sample count.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'baseline_polynomial', {x, y, degree, clips});
end
