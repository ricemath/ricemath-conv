function [result, err] = peak_area_baseline_u(x, y, lo, hi, std_y)
% PEAK_AREA_BASELINE_U Call the C peak_area_baseline_u function.
%   result = ricemath.conv.peak_area_baseline_u(x, y, lo, hi, std_y)
%   Inputs: real vectors and real scalars; a peak is a vector of 10 values:
%   index, position, height, fit_height, prominence, left_base, right_base,
%   width, left_x, right_x (the indices count from 0).
%   Output: a real value; find_peaks gives one row of 10 values for each peak;
%   the _u form gives a struct with value and std_dev.
%   Note: independent standard uncertainties of `y`.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'peak_area_baseline_u', {x, y, lo, hi, std_y});
end
