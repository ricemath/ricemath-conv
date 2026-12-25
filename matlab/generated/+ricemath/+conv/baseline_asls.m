function [result, err] = baseline_asls(y, lambda, p, max_iter, tol)
% BASELINE_ASLS Call the C baseline_asls function.
%   result = ricemath.conv.baseline_asls(y, lambda, p, max_iter, tol)
%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are
%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.
%   Output: column vector, single if any input is single;
%   length helpers return a scalar.
%   Fields: values, plus std_dev for the _u form and filter for
%   resample_poly_kaiser.
%   Note: the work buffer holds `double` values; returns the number of solves.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'baseline_asls', {y, lambda, p, max_iter, tol});
end
