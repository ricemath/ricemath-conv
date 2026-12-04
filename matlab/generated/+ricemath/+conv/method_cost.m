function [result, err] = method_cost(method, nx, nk, complex)
% METHOD_COST Call the C method_cost function.
%   result = ricemath.conv.method_cost(method, nx, nk, complex)
%   method: real integer array (code).
%   nx: real integer array (samples).
%   nk: real integer array (samples).
%   complex: real integer array (code).
%   Output: real array, broadcast input shape; single if any input is single.
%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'method_cost', method, nx, nk, complex);
end
