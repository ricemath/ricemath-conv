function [result, err] = circular_convolve_3d(x, shape, k, k_shape)
% CIRCULAR_CONVOLVE_3D Call the C circular_convolve_3d function.
%   result = ricemath.conv.circular_convolve_3d(x, shape, k, k_shape)
%   Inputs: full real vectors; rows, k_rows, axis, mode, block, iterations are scalars.
%   lens and shape contain integer lengths; shape and k_shape have three entries; axis is zero-based.
%   Output: column vector, single if any input is single; GCV returns a scalar.
%   Work buffers are private; FIR history starts at zero on every call.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'circular_convolve_3d', {x, shape, k, k_shape});
end
