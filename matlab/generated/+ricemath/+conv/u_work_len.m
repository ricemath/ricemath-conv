function [result, err] = u_work_len(nx, nk, mode)
% U_WORK_LEN Call the C u_work_len function.
%   result = ricemath.conv.u_work_len(nx, nk, mode)
%   nx: real integer array (samples).
%   nk: real integer array (samples).
%   mode: real integer array (code).
%   Output: real array, broadcast input shape; single if any input is single.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'u_work_len', nx, nk, mode);
end
