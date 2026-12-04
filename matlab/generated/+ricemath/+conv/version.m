function [result, err] = version()
% VERSION Return the core library version string.
%   result = ricemath.conv.version() takes no inputs.
%   Output: version text. Errors: none.
% Copyright (c) 2026 Kevin J. Rice

    [result, err] = ricemath_conv_call(nargout, 'version');
end
