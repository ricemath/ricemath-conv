function [result, err] = peak_area_baseline(x, y, lo, hi, varargin)
% PEAK_AREA_BASELINE Call the C peak_area_baseline function.
%   result = ricemath.conv.peak_area_baseline(x, y, lo, hi, varargin)
%   Inputs: real vectors and real scalars; a peak is a vector of 10 values:
%   index, position, height, fit_height, prominence, left_base, right_base,
%   width, left_x, right_x (the indices count from 0).
%   Output: a real value; find_peaks gives one row of 10 values for each peak;
%   the _u form gives a struct with value and std_dev.
%   Note: area above the chord between the curve values at `lo` and `hi`.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    if ~isempty(varargin)
        if numel(varargin) ~= 1
            error('ricemath:conv:invalid_input', 'Wrong number of uncertainty arguments');
        end
        [result, err] = ricemath_conv_call(nargout, 'peak_area_baseline_u', {x, y, lo, hi, varargin{1}});
        return;
    end
    [result, err] = ricemath_conv_call(nargout, 'peak_area_baseline', {x, y, lo, hi});
end
