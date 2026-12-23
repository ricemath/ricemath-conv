function [result, err] = circular_correlate_u(x, k, std_dev, std_dev_k)
% CIRCULAR_CORRELATE_U Call the C circular_correlate_u function.
%   result = ricemath.conv.circular_correlate_u(x, k, std_dev, std_dev_k)
%   Inputs: full real vectors; rows, k_rows, axis, mode, block, iterations are scalars.
%   lens and shape contain integer lengths; shape has two entries; axis is zero-based.
%   Output: column vector, single if any input is single; GCV returns a scalar.
%   Result fields: values and std_dev; independent sample errors.
%   Work buffers are private; FIR history starts at zero on every call.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'circular_correlate_u', {x, k, std_dev, std_dev_k});
end
