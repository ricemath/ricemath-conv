function [result, err] = circular_correlate_2d(x, rows, k, k_rows)
% CIRCULAR_CORRELATE_2D Call the C circular_correlate_2d function.
%   result = ricemath.conv.circular_correlate_2d(x, rows, k, k_rows)
%   Inputs: full real vectors; rows, k_rows, axis, mode, block, iterations are scalars.
%   lens and shape contain integer lengths; shape has two entries; axis is zero-based.
%   Output: column vector, single if any input is single; GCV returns a scalar.
%   Work buffers are private; FIR history starts at zero on every call.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'circular_correlate_2d', {x, rows, k, k_rows});
end
