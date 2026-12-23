function [result, err] = tikhonov_gcv(y, k, lambda, varargin)
% TIKHONOV_GCV Call the C tikhonov_gcv function.
%   result = ricemath.conv.tikhonov_gcv(y, k, lambda)
%   Inputs: full real vectors; rows, k_rows, axis, mode, block, iterations are scalars.
%   lens and shape contain integer lengths; shape has two entries; axis is zero-based.
%   Output: column vector, single if any input is single; GCV returns a scalar.
%   Optional std_dev: scalar or one per sample; finite, nonnegative.
%   Returns values and std_dev; sample errors are independent.
%   Work buffers are private; FIR history starts at zero on every call.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    if ~isempty(varargin)
        if numel(varargin) > 1
            error('ricemath:conv:invalid_input', 'Too many uncertainty arguments');
        end
        std_dev = varargin{1};
        [result, err] = ricemath_conv_call(nargout, 'tikhonov_gcv_u', {y, k, lambda, std_dev});
        return;
    end
    [result, err] = ricemath_conv_call(nargout, 'tikhonov_gcv', {y, k, lambda});
end
