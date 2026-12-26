function [result, err] = savgol_filter(x, window, degree, deriv, delta, edge, cval, varargin)
% SAVGOL_FILTER Call the C savgol_filter function.
%   result = ricemath.conv.savgol_filter(x, window, degree, deriv, delta, edge, cval, varargin)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: edge 0..4 is reflect, nearest, constant, periodic, polynomial; the work buffer holds `double` values.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    if ~isempty(varargin)
        if numel(varargin) ~= 1
            error('ricemath:conv:invalid_input', 'Too many uncertainty arguments');
        end
        [result, err] = ricemath_conv_call(nargout, 'savgol_filter_u', {x, window, degree, deriv, delta, edge, cval, varargin{1}});
        return;
    end
    [result, err] = ricemath_conv_call(nargout, 'savgol_filter', {x, window, degree, deriv, delta, edge, cval});
end
