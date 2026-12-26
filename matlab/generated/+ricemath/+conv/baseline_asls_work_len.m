function [result, err] = baseline_asls_work_len(n)
% BASELINE_ASLS_WORK_LEN Call the C baseline_asls_work_len function.
%   result = ricemath.conv.baseline_asls_work_len(n)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: length helper, in `double` words.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'baseline_asls_work_len', {n});
end
