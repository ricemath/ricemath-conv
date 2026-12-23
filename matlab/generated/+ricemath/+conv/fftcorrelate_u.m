function [result, err] = fftcorrelate_u(x, k, std_dev, std_dev_k, mode)
% FFTCORRELATE_U Call the C fftcorrelate_u function.
%   result = ricemath.conv.fftcorrelate_u(x, k, std_dev, std_dev_k, mode)
%   Inputs: full real vectors; rows, k_rows, axis, mode, block, iterations are scalars.
%   lens and shape contain integer lengths; shape has two entries; axis is zero-based.
%   Output: column vector, single if any input is single; GCV returns a scalar.
%   Result fields: values and std_dev; independent sample errors.
%   Work buffers are private; FIR history starts at zero on every call.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'fftcorrelate_u', {x, k, std_dev, std_dev_k, mode});
end
