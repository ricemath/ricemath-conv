function [result, err] = tikhonov_gcv_u(y, k, lambda, std_dev)
% TIKHONOV_GCV_U Call the C tikhonov_gcv_u function.
%   result = ricemath.conv.tikhonov_gcv_u(y, k, lambda, std_dev)
%   Inputs: full real vectors; rows, k_rows, axis, mode, block, iterations are scalars.
%   lens and shape contain integer lengths; shape has two entries; axis is zero-based.
%   Output: column vector, single if any input is single; GCV returns a scalar.
%   Result fields: values and std_dev; independent sample errors.
%   Work buffers are private; FIR history starts at zero on every call.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'tikhonov_gcv_u', {y, k, lambda, std_dev});
end
