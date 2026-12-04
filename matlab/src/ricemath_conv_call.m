function result = ricemath_conv_call(name, varargin)
    % RICEMATH_CONV_CALL Broadcast real arrays and call the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice

    shape = 0;
    use_single = false;
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~(isa(value, 'double') || isa(value, 'single')) || ...
                ~isreal(value) || issparse(value)
            error('ricemath:conv:invalid_input', 'Inputs must be full real floating arrays');
        end
        use_single = use_single || isa(value, 'single');
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    for index = 1:numel(varargin)
        varargin{index} = bsxfun(@plus, double(varargin{index}), shape);
        if use_single
            varargin{index} = single(varargin{index});
        end
    end
    result = ricemath_conv_mex(name, varargin{:});
end
