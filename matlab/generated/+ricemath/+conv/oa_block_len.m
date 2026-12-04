function result = oa_block_len(nx, nk)
% OA_BLOCK_LEN Call the C oa_block_len function.
%   result = ricemath.conv.oa_block_len(nx, nk)
%   nx: real integer array (samples).
%   nk: real integer array (samples).
%   Output: real array, broadcast input shape; single if any input is single.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_conv_call('oa_block_len', nx, nk);
end
