function [result, err] = ricemath_conv_call(outputs, name, varargin)
    % RICEMATH_CONV_CALL Broadcast real arrays and call the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice

    if numel(varargin) == 1 && iscell(varargin{1})
        [result, err] = ricemath_conv_mex(name, varargin{1}{:});
    else
        [result, err] = broadcast_call(name, varargin{:});
    end
    if ~isempty(err)
        if strcmp(err.kind_name, 'invalid_input')
            err.message = ['invalid input ', err.field, ': ', err.reason];
        else
            err.message = [strrep(err.kind_name, '_', ' '), ': ', err.reason];
        end
        result = [];
        if outputs < 2
            error(['ricemath:conv:', err.kind_name], '%s', err.message);
        end
    end
end

function [result, err] = broadcast_call(name, varargin)
    % Expand scalar-helper arguments without narrowing mixed precision integers.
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
    [result, err] = ricemath_conv_mex(name, varargin{:});
end
