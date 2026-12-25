function [result, err] = savgol_filter_work_len(window, degree)
% SAVGOL_FILTER_WORK_LEN Call the C savgol_filter_work_len function.
%   result = ricemath.conv.savgol_filter_work_len(window, degree)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: length helper, in `double` words.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'savgol_filter_work_len', {window, degree});
end
