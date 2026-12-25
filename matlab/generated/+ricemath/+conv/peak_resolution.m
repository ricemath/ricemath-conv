function [result, err] = peak_resolution(first, second, varargin)
% PEAK_RESOLUTION Call the C peak_resolution function.
%   result = ricemath.conv.peak_resolution(first, second, varargin)
%   Inputs: real vectors and real scalars; a peak is a vector of 10 values:
%   index, position, height, fit_height, prominence, left_base, right_base,
%   width, left_x, right_x (the indices count from 0).
%   Output: a real value; find_peaks gives one row of 10 values for each peak;
%   the _u form gives a struct with value and std_dev.
%   Note: of two peaks.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    if ~isempty(varargin)
        if numel(varargin) ~= 2
            error('ricemath:conv:invalid_input', 'Wrong number of uncertainty arguments');
        end
        [result, err] = ricemath_conv_call(nargout, 'peak_resolution_u', {first, second, varargin{1}, varargin{2}});
        return;
    end
    [result, err] = ricemath_conv_call(nargout, 'peak_resolution', {first, second});
end
