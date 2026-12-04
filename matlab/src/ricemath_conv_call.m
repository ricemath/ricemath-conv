function result = ricemath_conv_call(name, varargin)
    % RICEMATH_CONV_CALL Broadcast real arrays and call the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice

    shape = 0;
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~(isa(value, 'double') || isa(value, 'single')) || ...
                ~isreal(value) || issparse(value)
            error('ricemath:conv:invalid_input', 'Inputs must be full real floating arrays');
        end
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch
            error('ricemath:conv:invalid_input', 'Input shapes must broadcast');
        end
    end
    for index = 1:numel(varargin)
        varargin{index} = bsxfun(@plus, varargin{index}, cast(shape, class(varargin{index})));
    end
    result = ricemath_conv_mex(name, varargin{:});
end
