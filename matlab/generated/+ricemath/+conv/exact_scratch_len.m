function [result, err] = exact_scratch_len(nx, nk)
% EXACT_SCRATCH_LEN Call the C exact_scratch_len function.
%   result = ricemath.conv.exact_scratch_len(nx, nk)
%   nx: real integer array (samples).
%   nk: real integer array (samples).
%   Output: real array, broadcast input shape; single if any input is single.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'exact_scratch_len', nx, nk);
end
