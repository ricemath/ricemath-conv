function [result, err] = resample_poly(x, up, down, h, varargin)
% RESAMPLE_POLY Call the C resample_poly function.
%   result = ricemath.conv.resample_poly(x, up, down, h, varargin)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: returns the written sample count.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    if ~isempty(varargin)
        if numel(varargin) ~= 1
            error('ricemath:conv:invalid_input', 'Too many uncertainty arguments');
        end
        [result, err] = ricemath_conv_call(nargout, 'resample_poly_u', {x, up, down, h, varargin{1}});
        return;
    end
    [result, err] = ricemath_conv_call(nargout, 'resample_poly', {x, up, down, h});
end
