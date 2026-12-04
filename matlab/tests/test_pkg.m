function test_pkg()
    % TEST_PKG Install and exercise a package without the checkout on the path.
    % Copyright (c) 2026 Kevin J. Rice

    root = tempname();
    mkdir(root);
    old_path = path();
    [prefix, archprefix] = pkg('prefix');
    list = pkg('local_list');
    cleanup = onCleanup(@() restore_package(root, old_path, prefix, archprefix, list));
    addpath('matlab/pkg');
    archive = build_pkg(fullfile(root, 'build'), which('ricemath_conv_mex'));
    assert(exist(archive, 'file') == 2);
    pkg('prefix', fullfile(root, 'install'), fullfile(root, 'arch'));
    pkg('local_list', fullfile(root, 'packages'));
    pkg('install', '-local', archive);
    rmpath('matlab/src', 'matlab/generated', 'target/matlab');
    clear ricemath_conv_mex;
    pkg('load', 'ricemath-conv');
    assert(strncmp(which('ricemath_conv_mex'), root, numel(root)));
    assert(strncmp(which('ricemath.conv.convolve'), root, numel(root)));
    [result, err] = ricemath.conv.convolve(single([1, 2]), single(1), 0);
    assert(isequal(result, single([1; 2])) && isempty(err));
    pkg('uninstall', '-local', 'ricemath-conv');
    clear cleanup;
    assert(exist(root, 'dir') == 0);
end

function restore_package(root, old_path, prefix, archprefix, list)
    % Restore caller package settings even after an assertion failure.
    clear ricemath_conv_mex;
    path(old_path);
    pkg('prefix', prefix, archprefix);
    pkg('local_list', list);
    if exist(root, 'dir')
        rmdir(root, 's');
    end
end

%!test
%! % Given a built MEX, when packaged locally, then loading uses only installed files.
%! test_pkg();
