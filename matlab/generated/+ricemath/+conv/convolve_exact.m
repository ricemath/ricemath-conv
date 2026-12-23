function [result, err] = convolve_exact(x, k)
% CONVOLVE_EXACT Call the C convolve_exact function.
%   result = ricemath.conv.convolve_exact(x, k)
%   Inputs: full int64 vectors; rows, k_rows, axis, mode, block, iterations are scalars.
%   lens and shape contain integer lengths; shape has two entries; axis is zero-based.
%   Output: column vector, single if any input is single; GCV returns a scalar.
%   Result fields: hi (int64), lo (uint64);
%   value = hi * 2^64 + lo.
%   Work buffers are private; FIR history starts at zero on every call.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'convolve_exact', {x, k});
end
