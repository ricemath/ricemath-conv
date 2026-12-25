function [result, err] = baseline_blank(y, blank, scale, varargin)
% BASELINE_BLANK Call the C baseline_blank function.
%   result = ricemath.conv.baseline_blank(y, blank, scale, varargin)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: length helper.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    if ~isempty(varargin)
        if numel(varargin) ~= 2
            error('ricemath:conv:invalid_input', 'Too many uncertainty arguments');
        end
        [result, err] = ricemath_conv_call(nargout, 'baseline_blank_u', {y, blank, scale, varargin{1}, varargin{2}});
        return;
    end
    [result, err] = ricemath_conv_call(nargout, 'baseline_blank', {y, blank, scale});
end
