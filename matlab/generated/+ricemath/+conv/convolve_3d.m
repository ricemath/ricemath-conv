function [result, err] = convolve_3d(x, shape, k, k_shape, mode, varargin)
% CONVOLVE_3D Call the C convolve_3d function.
%   result = ricemath.conv.convolve_3d(x, shape, k, k_shape, mode)
%   Inputs: full real vectors; rows, k_rows, axis, mode, block, iterations are scalars.
%   lens and shape contain integer lengths; shape and k_shape have three entries; axis is zero-based.
%   Output: column vector, single if any input is single; GCV returns a scalar.
%   Optional std_dev: scalar or one per sample; finite, nonnegative.
%   Returns values and std_dev; sample errors are independent.
%   Work buffers are private; FIR history starts at zero on every call.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    if ~isempty(varargin)
        if numel(varargin) > 2
            error('ricemath:conv:invalid_input', 'Too many uncertainty arguments');
        end
        std_dev = varargin{1};
        std_dev_k = 0;
        if numel(varargin) == 2
            std_dev_k = varargin{2};
        end
        [result, err] = ricemath_conv_call(nargout, 'convolve_3d_u', {x, shape, k, k_shape, std_dev, std_dev_k, mode});
        return;
    end
    [result, err] = ricemath_conv_call(nargout, 'convolve_3d', {x, shape, k, k_shape, mode});
end
