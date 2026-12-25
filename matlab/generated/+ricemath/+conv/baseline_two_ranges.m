function [result, err] = baseline_two_ranges(x, y, left, right)
% BASELINE_TWO_RANGES Call the C baseline_two_ranges function.
%   result = ricemath.conv.baseline_two_ranges(x, y, left, right)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: `left` and `right` are [low, high] pairs; returns the sample count.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'baseline_two_ranges', {x, y, left, right});
end
