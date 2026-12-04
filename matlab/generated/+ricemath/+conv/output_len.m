function result = output_len(nx, nk, mode)
% OUTPUT_LEN Call the C output_len function.
%   result = ricemath.conv.output_len(nx, nk, mode)
%   nx: real integer array (samples).
%   nk: real integer array (samples).
%   mode: real integer array (code).
%   Output: real array, broadcast input shape; single if any input is single.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_conv_call('output_len', nx, nk, mode);
end
