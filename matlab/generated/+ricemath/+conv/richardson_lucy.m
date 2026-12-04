function [result, err] = richardson_lucy(y, k, iterations)
% RICHARDSON_LUCY Call the C richardson_lucy function.
%   result = ricemath.conv.richardson_lucy(y, k, iterations)
%   Inputs: full real vectors; rows, k_rows, axis, mode, block, iterations are scalars.
%   lens and shape contain integer lengths; shape has two entries; axis is zero-based.
%   Output: column vector, single if any input is single; GCV returns a scalar.
%   Work buffers are private; FIR history starts at zero on every call.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'richardson_lucy', {y, k, iterations});
end
