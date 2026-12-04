function [result, err] = wiener_scratch_len(ny)
% WIENER_SCRATCH_LEN Call the C wiener_scratch_len function.
%   result = ricemath.conv.wiener_scratch_len(ny)
%   ny: real integer array (samples).
%   Output: real array, broadcast input shape; single if any input is single.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'wiener_scratch_len', ny);
end
