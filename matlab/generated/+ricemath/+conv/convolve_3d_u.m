function [result, err] = convolve_3d_u(x, shape, k, k_shape, std_dev, std_dev_k, mode)
% CONVOLVE_3D_U Call the C convolve_3d_u function.
%   result = ricemath.conv.convolve_3d_u(x, shape, k, k_shape, std_dev, std_dev_k, mode)
%   Inputs: full real vectors; rows, k_rows, axis, mode, block, iterations are scalars.
%   lens and shape contain integer lengths; shape and k_shape have three entries; axis is zero-based.
%   Output: column vector, single if any input is single; GCV returns a scalar.
%   Result fields: values and std_dev; independent sample errors.
%   Work buffers are private; FIR history starts at zero on every call.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'convolve_3d_u', {x, shape, k, k_shape, std_dev, std_dev_k, mode});
end
