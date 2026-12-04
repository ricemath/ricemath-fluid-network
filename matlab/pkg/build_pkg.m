function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage an Octave binary package outside the repository.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    root = canonicalize_file_name(root);
    out_dir = make_absolute_filename(out_dir);
    parent = out_dir;
    while ~exist(parent, 'dir')
        parent = fileparts(parent);
    end
    parent = canonicalize_file_name(parent);
    assert(~strcmp(parent, root) && ...
           ~strncmp(parent, [root, filesep()], numel(root) + 1), ...
           'Package output must be outside the repository');
    assert(exist(mex_file, 'file') ~= 0, 'MEX file does not exist');
    mex_file = canonicalize_file_name(mex_file);
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '(?m)^Version: ([^\n]+)', 'tokens', 'once');
    name = ['ricemath-fluidnetwork-', version{1}];
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_fluidnetwork_mex.', mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    % Octave requires COPYING; retain the two original licence files as well.
    write_text(fullfile(package, 'COPYING'), ...
               [fileread(fullfile(root, 'LICENSE-MIT')), char(10), ...
                fileread(fullfile(root, 'LICENSE-APACHE'))]);
    original_dir = pwd();
    restore_dir = onCleanup(@() cd(original_dir));
    cd(root);
    [status, catalogue] = system('python3 -I tools/matlab/gen_mex.py --list');
    clear restore_dir;
    assert(status == 0, 'Cannot list generated functions');
    names = strsplit(strtrim(catalogue));
    index = sprintf('ricemath-fluidnetwork >> RiceMath fluid network\nHydraulics\n');
    for entry = 1:numel(names)
        index = [index, sprintf(' ricemath.fluidnetwork.%s\n', names{entry})];
    end
    write_text(fullfile(package, 'INDEX'), index);
    archive = fullfile(out_dir, [name, '.tar.gz']);
    tar(archive, {name}, stage);
end

function write_text(filename, text)
    % Close every staging file even if a write fails.
    fid = fopen(filename, 'w');
    assert(fid >= 0, 'Cannot open staging file');
    cleanup = onCleanup(@() fclose(fid));
    assert(fwrite(fid, text, 'char') == numel(text), 'Incomplete staging write');
end
