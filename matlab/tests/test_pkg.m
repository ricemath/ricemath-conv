function test_pkg(root, mex_file)
    % TEST_PKG Isolate pkg settings in a child Octave process.
    % Copyright (c) 2026 Kevin J. Rice

    if nargin == 0
        root = tempname();
        mkdir(root);
        cleanup = onCleanup(@() rmdir(root, 's'));
        tests = fullfile(pwd(), 'matlab', 'tests');
        expression = sprintf(['addpath(''%s''); try; test_pkg(''%s'', ''%s''); ', ...
                              'catch fault; disp(fault.message); exit(1); end; exit(0);'], ...
                             strrep(tests, '''', ''''''), root, ...
                             strrep(which('ricemath_conv_mex'), '''', ''''''));
        quoted = strrep(expression, '''', '''"''"''');
        [status, output] = system(['octave --no-gui --norc --quiet --eval ''', quoted, '''']);
        assert(status == 0, '%s', output);
        return
    end
    checkout = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    addpath(fullfile(checkout, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(root, 'build'), mex_file);
    assert(exist(archive, 'file') == 2);
    entries = dir(fullfile(root, 'build'));
    assert(numel(entries) == 3, 'Staging folder was not removed');
    contents = untar(archive, fullfile(root, 'inspect'));
    assert(any(cellfun(@(entry) ~isempty(strfind(entry, 'LICENSE-MIT')), contents)));
    assert(any(cellfun(@(entry) ~isempty(strfind(entry, 'LICENSE-APACHE')), contents)));
    index_file = dir(fullfile(root, 'inspect', '*', 'INDEX'));
    index = fileread(fullfile(index_file(1).folder, index_file(1).name));
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0);
    for name = strsplit(strtrim(names), sprintf('\n'))
        assert(~isempty(strfind(index, [' ricemath.conv.', name{1}, sprintf('\n')])));
    end
    try
        build_pkg(fullfile(checkout, 'matlab', 'pkg', 'forbidden-output'), mex_file);
        error('test:missing', 'Expected checkout output rejection');
    catch fault
        assert(~isempty(strfind(fault.message, 'outside the source checkout')));
    end
    assert(exist(fullfile(checkout, 'matlab', 'pkg', 'forbidden-output'), 'dir') == 0);
    pkg('prefix', fullfile(root, 'install'), fullfile(root, 'arch'));
    pkg('local_list', fullfile(root, 'packages'));
    pkg('install', '-local', archive);
    addpath(fullfile(checkout, 'matlab', 'src'), fullfile(checkout, 'matlab', 'generated'), ...
            fullfile(checkout, 'target', 'matlab'));
    rmpath(fullfile(checkout, 'matlab', 'src'), fullfile(checkout, 'matlab', 'generated'), ...
           fullfile(checkout, 'target', 'matlab'));
    clear ricemath_conv_mex;
    pkg('load', 'ricemath-conv');
    assert(strncmp(which('ricemath_conv_mex'), root, numel(root)));
    assert(strncmp(which('ricemath.conv.convolve'), root, numel(root)));
    [result, err] = ricemath.conv.convolve(single([1, 2]), single(1), 0);
    assert(isequal(result, single([1; 2])) && isempty(err));
    pkg('uninstall', '-local', 'ricemath-conv');
end

%!test
%! % Given a built MEX, when packaged locally, then loading uses only installed files.
%! test_pkg();
