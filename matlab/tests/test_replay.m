function test_replay(errors_only)
    % TEST_REPLAY Compare every native fixture row through public wrappers.
    % Copyright (c) 2026 Kevin J. Rice

    if nargin == 0
        errors_only = false;
    end
    path = getenv('RICEMATH_CONV_RESULTS');
    assert(~isempty(path), 'RICEMATH_CONV_RESULTS must name the native fixture results');
    rows = strsplit(fileread(path), '\n');
    seen = {};
    kinds = [];
    differences = {};
    count = 0;
    ending = -1;
    for line = 1:numel(rows)
        fields = strsplit(rows{line}, sprintf('\t'));
        if isempty(rows{line})
            continue
        elseif strncmp(rows{line}, 'END', 3)
            ending = sscanf(rows{line}(5:end), '%d');
            continue
        end
        assert(numel(fields) == 8 && strcmp(fields{1}, 'R'), 'Invalid replay line %d', line);
        count = count + 1;
        name = fields{3};
        seen{end + 1} = name;
        status = str2double(fields{7});
        if errors_only && (status == 0 || any(kinds == status))
            continue
        end
        kinds(end + 1) = status;
        try
            replay_row(fields, errors_only);
        catch fault
            differences{end + 1} = sprintf('line %d %s: %s', line, name, fault.message);
        end
    end
    assert(isscalar(ending) && count == ending, 'Replay count differs from END');
    names = ricemath_conv_mex('functions');
    names(strcmp(names, 'version')) = [];
    seen = [seen, test_transforms(), test_resample(), test_peaks()];
    assert(all(ismember(names, seen)), 'A bound function has no replay line');
    fprintf('MATLAB replay: %d rows, %d functions, %d differences\n', ...
            count, numel(unique(seen)), numel(differences));
    for index = 1:min(10, numel(differences))
        fprintf('%s\n', differences{index});
    end
    assert(isempty(differences), 'Native fixture replay differs');
end

function replay_row(fields, errors_only)
    % The native protocol stores unpositioned core status and one detail field.
    args = replay_args(fields{3}, decode(fields{5}), strcmp(fields{2}, 'f32'));
    call = ['ricemath.conv.', fields{3}];
    [result, err] = feval(call, args{:});
    status = 0;
    detail = '-';
    if ~isempty(err)
        status = mod(err.status, 256);
        if ~isempty(err.field)
            detail = err.field;
        end
    end
    assert(status == str2double(fields{7}), 'Status differs');
    assert(strcmp(detail, fields{8}), 'Detail field differs');
    % Widen singles exactly as the native protocol does, including NaN bits.
    assert(isequal(num2hex(double(result(:))), num2hex(decode(fields{6}))), 'Bits differ');
    if errors_only
        assert(isempty(result) && isfield(err, 'reason') && isfield(err, 'position'));
        assert(~any(isfield(err, {'expected', 'found', 'index', ...
                                  'expected_value', 'found_value'})));
        try
            feval(call, args{:});
            error('test:missing', 'Expected a C error');
        catch fault
            assert(strcmp(fault.identifier, ['ricemath:conv:', err.kind_name]));
            assert(~isempty(strfind(fault.message, err.message)));
        end
    end
end

function values = decode(text)
    % A dash represents no values, never a hexadecimal number.
    values = zeros(0, 1);
    if ~strcmp(text, '-')
        values = hex2num(strsplit(text, ',')');
    end
end

function args = replay_args(name, a, narrow)
    % Translate the native flat protocol to the public slice signatures.
    samples = [1, 2];
    if ~isempty(strfind(name, '_axis'))
        args = {a(6:5 + a(5)), a(1:2), a(3), a(6 + a(5):end), a(4)};
        samples = [1, 4];
    elseif ~isempty(strfind(name, '_batch'))
        args = {a(4:3 + a(2)), a(4 + a(2):3 + a(2) + a(3)), a(4 + a(2) + a(3):end), a(1)};
        samples = [1, 3];
    elseif ~isempty(strfind(name, '_2d'))
        args = {a(4:3 + a(3)), a(1), a(4 + a(3):end), a(2)};
        samples = [1, 3];
    elseif strcmp(name, 'wiener_deconvolve_nsr')
        args = {a(3:2 + a(1)), a(3 + a(1):2 + a(1) + a(2)), a(3 + a(1) + a(2):end)};
        samples = [1, 2, 3];
    elseif any(strcmp(name, {'circular_convolve', 'circular_correlate', 'direct_fir'}))
        args = {a(2:1 + a(1)), a(2 + a(1):end)};
    elseif any(strcmp(name, {'convolve', 'correlate', 'fftconvolve', 'fftcorrelate', ...
                             'oaconvolve', 'oacorrelate', 'convolve_auto', 'correlate_auto', ...
                             'overlap_save', 'wiener_deconvolve', 'tikhonov_gcv', ...
                             'richardson_lucy'}))
        args = {a(3:2 + a(2)), a(3 + a(2):end), a(1)};
    else
        args = num2cell(a);
        samples = find(cellfun(@(v) double(single(v)) == v, args), 1);
    end
    if narrow
        args(samples) = cellfun(@single, args(samples), 'UniformOutput', false);
    end
end

%!test
%! % Given native fixture results, when replayed, then all rows match bit for bit.
%! test_replay();

%!test
%! % Given no results path, when replayed, then failure names the variable.
%! saved = getenv('RICEMATH_CONV_RESULTS');
%! cleanup = onCleanup(@() setenv('RICEMATH_CONV_RESULTS', saved));
%! setenv('RICEMATH_CONV_RESULTS', '');
%! try
%!     test_replay();
%!     error('test:missing', 'Expected an unset-variable error');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'RICEMATH_CONV_RESULTS')));
%! end
