function [result, err] = correlate_axis(x, shape, axis, k, mode)
% CORRELATE_AXIS Call the C correlate_axis function.
%   result = ricemath.conv.correlate_axis(x, shape, axis, k, mode)
%   Inputs: full real vectors; rows, k_rows, axis, mode, block, iterations are scalars.
%   lens and shape contain integer lengths; shape has two entries; axis is zero-based.
%   Output: column vector, single if any input is single; GCV returns a scalar.
%   Work buffers are private; FIR history starts at zero on every call.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'correlate_axis', {x, shape, axis, k, mode});
end
