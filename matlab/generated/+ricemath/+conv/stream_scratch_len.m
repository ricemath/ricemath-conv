function [result, err] = stream_scratch_len(nk, block)
% STREAM_SCRATCH_LEN Call the C stream_scratch_len function.
%   result = ricemath.conv.stream_scratch_len(nk, block)
%   nk: real integer array (samples).
%   block: real integer array (samples).
%   Output: real array, broadcast input shape; single if any input is single.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'stream_scratch_len', nk, block);
end
