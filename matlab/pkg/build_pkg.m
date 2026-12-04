function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package outside the source checkout.
    % Copyright (c) 2026 Kevin J. Rice

    repo = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    assert(exist(mex_file, 'file') ~= 0, 'MEX file does not exist');
    candidate = make_absolute_filename(out_dir);
    ancestor = candidate;
    while ~exist(ancestor, 'dir')
        ancestor = fileparts(ancestor);
    end
    resolved = canonicalize_file_name(ancestor);
    assert(~strcmp(resolved, repo) && ...
           ~strncmp(resolved, [repo, filesep()], numel(repo) + 1), ...
           'Package output must be outside the source checkout');
    [ok, message] = mkdir(candidate);
    assert(ok, message);
    stage = tempname(candidate);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    description = fullfile(repo, 'matlab', 'pkg', 'DESCRIPTION');
    metadata = fileread(description);
    version = regexp(metadata, 'Version: ([^\n]+)', 'tokens', 'once');
    manifest = fileread(fullfile(repo, 'Cargo.toml'));
    core = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, core{1}), 'Package version differs from Cargo.toml');
    name = ['ricemath-conv-', version{1}];
    package = fullfile(stage, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(repo, 'matlab', 'src'), fullfile(package, 'src'));
    copyfile(fullfile(repo, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(repo, 'matlab', 'generated', '+ricemath'), ...
             fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_conv_mex.', mexext()]));
    copyfile(description, fullfile(package, 'DESCRIPTION'));
    copyfile(fullfile(repo, 'LICENSE-MIT'), package);
    copyfile(fullfile(repo, 'LICENSE-APACHE'), package);
    % COPYING is the package manager's required licence entry point.
    copyfile(fullfile(repo, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    generator = fullfile(repo, 'tools', 'matlab', 'gen_mex.py');
    quoted = strrep(generator, '''', '''"''"''');
    [status, names] = system(['python3 -I ''', quoted, ''' --list']);
    assert(status == 0, 'Cannot enumerate gateway functions');
    handle = fopen(fullfile(package, 'INDEX'), 'w');
    assert(handle >= 0, 'Cannot write package INDEX');
    close_index = onCleanup(@() fclose(handle));
    fprintf(handle, 'ricemath-conv >> RiceMath convolution\nConvolution\n');
    for entry = strsplit(strtrim(names), sprintf('\n'))
        fprintf(handle, ' ricemath.conv.%s\n', entry{1});
    end
    clear close_index;
    archive = fullfile(candidate, [name, '.tar.gz']);
    tar(archive, {name}, stage);
end
