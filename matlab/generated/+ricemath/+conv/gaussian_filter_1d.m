function [result, err] = gaussian_filter_1d(x, sigma, order, truncate, edge, cval, varargin)
% GAUSSIAN_FILTER_1D Call the C gaussian_filter_1d function.
%   result = ricemath.conv.gaussian_filter_1d(x, sigma, order, truncate, edge, cval, varargin)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: edge 0..3 is reflect, nearest, constant, periodic.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    if ~isempty(varargin)
        if numel(varargin) ~= 1
            error('ricemath:conv:invalid_input', 'Too many uncertainty arguments');
        end
        [result, err] = ricemath_conv_call(nargout, 'gaussian_filter_1d_u', {x, sigma, order, truncate, edge, cval, varargin{1}});
        return;
    end
    [result, err] = ricemath_conv_call(nargout, 'gaussian_filter_1d', {x, sigma, order, truncate, edge, cval});
end
