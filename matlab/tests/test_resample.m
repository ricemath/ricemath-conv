function names = test_resample()
    % TEST_RESAMPLE Replay the reference rows of tests/data through the public wrappers.
    % Output: the function names that the rows covered.
    % Copyright (c) 2026 Kevin J. Rice

    folder = getenv('RICEMATH_CONV_DATA');
    if isempty(folder)
        folder = fullfile(fileparts(mfilename('fullpath')), '..', '..', 'tests', 'data');
    end
    [first, names] = replay(fullfile(folder, 'resample.tsv'));
    [later, extra] = replay(fullfile(folder, 'smoothing.tsv'));
    assert(first + later > 100, 'Too few reference rows replayed');
    names = [names, extra];
    % Each _u form is reached through the wrapper of its plain name.
    names = [names, strcat(names, '_u')];
    names = [names, {'resample_fourier_u', 'upfirdn_u'}];
end

function [checked, names] = replay(path)
    % Read one reference file in place and check every row.
    rows = strsplit(fileread(path), "\n");
    checked = 0;
    names = {};
    for line = 1:numel(rows)
        if isempty(rows{line}) || rows{line}(1) == '#'
            continue
        end
        fields = strsplit(rows{line}, "\t");
        row(fields);
        names{end + 1} = fields{1};
        checked = checked + 1;
    end
end

function row(f)
    % Compare one row at the tolerance of the Rust tests.
    name = f{1};
    switch name
        case 'upfirdn'
            got = ricemath.conv.upfirdn(list(f{6}), list(f{7}), num(f{3}), num(f{4}));
            assert(isequal(got, list(f{8})), [name ' differs']);
            single_got = ricemath.conv.upfirdn(single(list(f{6})), single(list(f{7})), ...
                                               num(f{3}), num(f{4}));
            assert(isa(single_got, 'single') && isequal(double(single_got), list(f{8})));
        case 'upfirdn_u'
            x = list(f{6});
            std_dev = list(f{5});
            if isscalar(std_dev)
                std_dev = repmat(std_dev, numel(x), 1);
            end
            got = ricemath.conv.upfirdn(x, list(f{7}), num(f{3}), num(f{4}), std_dev);
            close(got.std_dev, list(f{8}), 1e-13, name);
        case 'upfirdn_len'
            x = list(f{5});
            assert(ricemath.conv.upfirdn_len(x(1), x(2), num(f{3}), num(f{4})) == num(f{8}));
        case 'resample_poly_len'
            assert(ricemath.conv.resample_poly_len(num(f{5}), num(f{3}), num(f{4})) == num(f{8}));
        case 'kaiser_filter_len'
            assert(ricemath.conv.kaiser_filter_len(num(f{3}), num(f{4}), num(f{5})) == num(f{8}));
        case 'kaiser_lowpass'
            s = list(f{5});
            got = ricemath.conv.kaiser_lowpass(num(f{3}), num(f{4}), s(1), s(2));
            close(got, list(f{8}), 1e-13 * max(num(f{9}), 1), name);
        case 'resample_poly'
            got = ricemath.conv.resample_poly(list(f{6}), num(f{3}), num(f{4}), list(f{7}));
            close(got, list(f{8}), 1e-13 * num(f{9}), name);
        otherwise
            fourier_row(name, f);
    end
end

function fourier_row(name, f)
    % Uncertainty and Fourier rows.
    switch name
        case 'resample_poly_u'
            x = list(f{6});
            std_dev = list(f{5});
            if isscalar(std_dev)
                std_dev = repmat(std_dev, numel(x), 1);
            end
            got = ricemath.conv.resample_poly(x, num(f{3}), num(f{4}), list(f{7}), std_dev);
            close(got.std_dev, list(f{8}), 1e-13 * max(num(f{9}), 1), name);
        case 'resample_poly_kaiser'
            s = list(f{5});
            got = ricemath.conv.resample_poly_kaiser(list(f{6}), num(f{3}), num(f{4}), s(1), s(2));
            close(got.values, list(f{8}), 1e-13 * num(f{9}), name);
            taps = ricemath.conv.kaiser_filter_len(num(f{3}), num(f{4}), s(1));
            assert(numel(got.filter) == taps);
        case 'resample_fourier'
            want = list(f{8});
            got = ricemath.conv.resample_fourier(list(f{6}), numel(want));
            close(got, want, 1e-13 * max(num(f{9}), 1), name);
        case 'resample_fourier_u'
            x = list(f{6});
            got = ricemath.conv.resample_fourier(x, num(f{3}), list(f{5}));
            plain = ricemath.conv.resample_fourier(x, num(f{3}));
            assert(isequal(got.values, plain) && numel(got.std_dev) == num(f{3}));
        otherwise
            smoothing_row(name, f);
    end
end

function smoothing_row(name, f)
    % Savitzky-Golay and Gaussian rows.
    switch name
        case 'savgol_coeffs_work_len'
            assert(ricemath.conv.savgol_coeffs_work_len(num(f{3}), num(f{4})) == num(f{10}));
        case 'savgol_filter_work_len'
            assert(ricemath.conv.savgol_filter_work_len(num(f{3}), num(f{4})) == num(f{10}));
        case 'savgol_coeffs'
            got = ricemath.conv.savgol_coeffs(num(f{3}), num(f{4}), num(f{5}), num(f{6}));
            close(got, list(f{10}), 1e-13, name);
        case 'savgol_filter'
            got = ricemath.conv.savgol_filter(list(f{8}), num(f{3}), num(f{4}), num(f{5}), ...
                                              num(f{6}), edge(f{7}), 0);
            close(got, list(f{10}), 1e-12, name);
        case 'savgol_filter_u'
            got = ricemath.conv.savgol_filter(list(f{8}), num(f{3}), num(f{4}), num(f{5}), ...
                                              num(f{6}), edge(f{7}), 0, list(f{9}));
            close(got.std_dev, list(f{10}), 1e-12, name);
        case 'gaussian_kernel_len'
            assert(ricemath.conv.gaussian_kernel_len(num(f{3}), num(f{5})) == num(f{10}));
        case 'gaussian_kernel'
            got = ricemath.conv.gaussian_kernel(num(f{3}), num(f{4}), num(f{5}));
            close(got, list(f{10}), 1e-13, name);
        case 'gaussian_filter_1d'
            got = ricemath.conv.gaussian_filter_1d(list(f{8}), num(f{3}), num(f{4}), ...
                                                   num(f{5}), edge(f{7}), 0);
            close(got, list(f{10}), 1e-13, name);
        case 'gaussian_filter_1d_u'
            got = ricemath.conv.gaussian_filter_1d(list(f{8}), num(f{3}), num(f{4}), ...
                                                   num(f{5}), edge(f{7}), 0, list(f{9}));
            close(got.std_dev, list(f{10}), 1e-13, name);
        case {'gaussian_filter_2d', 'gaussian_filter_3d'}
            parts = strsplit(f{9}, '|');
            call = str2func(['ricemath.conv.' name]);
            got = call(list(f{8}), list(parts{1}), list(parts{2}), list(parts{3}), ...
                       num(parts{4}), edge(f{7}), 0);
            close(got, list(f{10}), 1e-13, name);
        otherwise
            error('test:unknown', 'Unknown reference function %s', name);
    end
end

function close(got, want, tolerance, name)
    % Absolute comparison with a stated tolerance.
    assert(numel(got) == numel(want), [name ' length differs']);
    assert(all(abs(got(:) - want(:)) <= tolerance), [name ' value differs']);
end

function value = num(text)
    value = str2double(text);
end

function values = list(text)
    % A dash is the empty list; entries are decimal text.
    values = zeros(0, 1);
    if ~strcmp(text, '-')
        values = str2double(strsplit(text, ','))';
    end
end

function code = edge(text)
    code = find(strcmp(text, {'reflect', 'nearest', 'constant', 'periodic'})) - 1;
end

%!test
%! % Given the reference files, when every row is replayed, then each result is within tolerance.
%! test_resample();

%!test
%! % Given up = 0, when resample_poly runs, then an invalid_input error is raised.
%! try
%!     ricemath.conv.resample_poly([1; 2], 0, 1, 1);
%!     error('test:missing', 'Expected an error');
%! catch fault
%!     assert(strcmp(fault.identifier, 'ricemath:conv:invalid_input'));
%! end

%!test
%! % Given a negative sigma, when gaussian_kernel_len runs, then the error detail names the input.
%! [result, err] = ricemath.conv.gaussian_kernel_len(-1, 4);
%! assert(isempty(result) && strcmp(err.kind_name, 'invalid_input'));
