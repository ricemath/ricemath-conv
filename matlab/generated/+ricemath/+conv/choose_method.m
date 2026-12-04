function result = choose_method(nx, nk, complex, finite)
% CHOOSE_METHOD Call the C choose_method function.
%   result = ricemath.conv.choose_method(nx, nk, complex, finite)
%   nx: real integer array (samples).
%   nk: real integer array (samples).
%   complex: real integer array (code).
%   finite: real integer array (code).
%   Output: real array, broadcast input shape; single if any input is single.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    result = ricemath_conv_call('choose_method', nx, nk, complex, finite);
end
