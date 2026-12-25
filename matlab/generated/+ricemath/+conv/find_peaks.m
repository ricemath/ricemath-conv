function [result, err] = find_peaks(x, y, limits)
% FIND_PEAKS Call the C find_peaks function.
%   result = ricemath.conv.find_peaks(x, y, limits)
%   Inputs: real vectors and real scalars; a peak is a vector of 10 values:
%   index, position, height, fit_height, prominence, left_base, right_base,
%   width, left_x, right_x (the indices count from 0).
%   Output: a real value; find_peaks gives one row of 10 values for each peak;
%   the _u form gives a struct with value and std_dev.
%   Note: `limits` holds `min_height`, `min_prominence`, `min_distance`, `min_width` and `width_fraction`, a value that is not finite means no limit; at most 512 peaks; returns the peak count.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'find_peaks', {x, y, limits});
end
