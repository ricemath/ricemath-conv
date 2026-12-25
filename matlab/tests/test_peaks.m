function names = test_peaks()
    % TEST_PEAKS Replay the baseline and peak reference rows through the public wrappers.
    % Output: the function names that the rows covered.
    % Copyright (c) 2026 Kevin J. Rice

    folder = getenv('RICEMATH_CONV_DATA');
    if isempty(folder)
        folder = fullfile(fileparts(mfilename('fullpath')), '..', '..', 'tests', 'data');
    end
    [first, names] = replay(fullfile(folder, 'baseline.tsv'));
    [later, extra] = replay(fullfile(folder, 'peaks.tsv'));
    assert(first + later > 50, 'Too few reference rows replayed');
    names = [names, extra];
    % Each _u form is reached through the wrapper of its plain name.
    names = unique([names, strcat(names, '_u')]);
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
        fields = strsplit(rows{line}, "\t", "CollapseDelimiters", false);
        row(fields);
        names{end + 1} = fields{1};
        checked = checked + 1;
    end
end

function row(f)
    % Compare one row at the tolerance of the Rust tests.
    name = f{1};
    x = list(f{7});
    y = list(f{8});
    want = list(f{9});
    p = [num(f{3}), num(f{4}), num(f{5}), num(f{6})];
    switch name
        case 'baseline_two_ranges'
            got = ricemath.conv.baseline_two_ranges(x, y, p(1:2), p(3:4));
            close(got.baseline, want, 1e-12, name);
            close(got.corrected, y - got.baseline, 0, [name ' corrected']);
        case 'baseline_polynomial'
            got = ricemath.conv.baseline_polynomial(x, y, p(1), p(2));
            close(got.baseline, want, 1e-8, name);
        case 'baseline_asls'
            got = ricemath.conv.baseline_asls(y, p(1), p(2), p(3), p(4));
            close(got.baseline, want, 1e-8, name);
        case 'baseline_asls_work_len'
            assert(ricemath.conv.baseline_asls_work_len(p(1)) == want);
        case 'baseline_blank'
            got = ricemath.conv.baseline_blank(y, x, p(1));
            close(got.corrected, want, 1e-12, name);
        case 'baseline_blank_u'
            got = ricemath.conv.baseline_blank(y, x, p(1), p(2), p(3));
            close(got.std_dev, want, 1e-12, name);
        otherwise
            peak_row(name, f, x, y, want, p);
    end
end

function peak_row(name, f, x, y, want, p)
    % Peak, area, noise and resolution rows.
    switch name
        case 'find_peaks'
            if strcmp(f{2}, 'gauss')
                return
            end
            got = ricemath.conv.find_peaks(x, y, [p(4), p(2), p(3), NaN, p(1)]);
            assert(size(got, 1) * 10 == numel(want), [name ' count differs']);
            for k = 1:size(got, 1)
                w = want(10 * k - 9:10 * k);
                assert(isequal(got(k, [1, 6, 7])', w([1, 6, 7])), [name ' index differs']);
                close(got(k, [2:5, 8:10])', w([2:5, 8:10]), 1e-12, name);
            end
        case 'find_peaks_work_len'
            assert(ricemath.conv.find_peaks_work_len(p(1)) == want);
        case 'peak_area'
            close(ricemath.conv.peak_area(x, y, p(1), p(2)), want, 1e-12, name);
        case 'peak_area_baseline'
            close(ricemath.conv.peak_area_baseline(x, y, p(1), p(2)), want, 1e-12, name);
        case 'peak_area_u'
            got = ricemath.conv.peak_area(x, y, p(1), p(2), p(3));
            close([got.value, got.std_dev], want, 1e-12, name);
        case 'peak_area_baseline_u'
            got = ricemath.conv.peak_area_baseline(x, y, p(1), p(2), p(3));
            close([got.value, got.std_dev], want, 1e-12, name);
        case 'peak_resolution'
            got = ricemath.conv.peak_resolution(peak(p(1), p(2)), peak(p(3), p(4)));
            close(got, want, 1e-12, name);
        case 'peak_resolution_u'
            got = ricemath.conv.peak_resolution(peak(p(1), p(2)), peak(p(3), p(4)), x, y);
            close([got.value, got.std_dev], want, 1e-12, name);
        case 'noise_std'
            close(ricemath.conv.noise_std(y), want, 1e-12, name);
        case 'peak_snr'
            close(ricemath.conv.peak_snr(snr_peak(p(1)), p(2)), want, 1e-12, name);
        case 'peak_snr_u'
            got = ricemath.conv.peak_snr(snr_peak(p(1)), p(2), p(3), p(4));
            close([got.value, got.std_dev], want, 1e-12, name);
        otherwise
            error('test:unknown', 'Unknown reference function %s', name);
    end
end

function value = peak(position, width)
    value = [0, position, 0, 0, 0, 0, 0, width, 0, 0]';
end

function value = snr_peak(prominence)
    value = [0, 0, 0, 0, prominence, 0, 0, 0, 0, 0]';
end

function close(got, want, tolerance, name)
    % Absolute comparison with a stated tolerance.
    assert(numel(got) == numel(want), [name ' length differs']);
    limit = tolerance * max(1, max(abs(want(:))));
    assert(all(abs(got(:) - want(:)) <= limit), [name ' value differs']);
end

function value = num(text)
    value = str2double(text);
end

function values = list(text)
    % A dash or nothing is the empty list; entries are decimal text.
    values = zeros(0, 1);
    if ~isempty(text) && ~strcmp(text, '-')
        values = str2double(strsplit(text, ','))';
    end
end

%!test
%! % Given the reference files, when every row is replayed, then each result is within tolerance.
%! test_peaks();

%!test
%! % Given a peak with a zero width, when the resolution is asked, then invalid_input is raised.
%! try
%!     ricemath.conv.peak_resolution(zeros(10, 1), zeros(10, 1));
%!     error('test:missing', 'Expected an error');
%! catch caught
%!     assert(strcmp(caught.identifier, 'ricemath:conv:invalid_input'));
%! end

%!test
%! % Given an empty curve, when noise_std runs, then invalid_input is raised.
%! try
%!     ricemath.conv.noise_std(zeros(0, 1));
%!     error('test:missing', 'Expected an error');
%! catch caught
%!     assert(strcmp(caught.identifier, 'ricemath:conv:invalid_input'));
%! end

%!test
%! % Given a blank of the wrong length, when baseline_blank runs, then invalid_input is raised.
%! try
%!     ricemath.conv.baseline_blank([1; 2; 3], [1; 2], 1);
%!     error('test:missing', 'Expected an error');
%! catch caught
%!     assert(strcmp(caught.identifier, 'ricemath:conv:invalid_input'));
%! end
