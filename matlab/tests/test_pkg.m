function test_pkg()
    % TEST_PKG Install and exercise only the staged package, restoring Octave state.
    % Copyright (c) 2026 Kevin J. Rice
    original_path = path();
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    out_dir = tempname();
    mkdir(out_dir);
    cleanup = onCleanup(@() restore_package(out_dir, original_path, ...
                                           prefix, archprefix, local_list));
    addpath(fullfile(pwd(), 'matlab', 'pkg'));
    mex_file = which('ricemath_fluidnetwork_mex');
    archive = build_pkg(fullfile(out_dir, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(out_dir, 'install'), fullfile(out_dir, 'arch'));
    pkg('local_list', fullfile(out_dir, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(pwd(), 'matlab', 'src'), fullfile(pwd(), 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_fluidnetwork_mex;
    pkg('load', 'ricemath-fluidnetwork');
    installed = which('ricemath_fluidnetwork_mex');
    assert(strncmp(installed, out_dir, numel(out_dir)));
    value = ricemath.fluidnetwork.reynolds(1, 1, 1);
    assert(value, 4 / pi, eps * 4);
    assert(ricemath.fluidnetwork.version(), '0.1.0');
    pkg('unload', 'ricemath-fluidnetwork');
    pkg('uninstall', '-local', 'ricemath-fluidnetwork');
    assert(isempty(pkg('list', 'ricemath-fluidnetwork')));
    clear cleanup;
    assert(~exist(out_dir, 'dir'));
end

function restore_package(out_dir, original_path, prefix, archprefix, local_list)
    % Restore process settings even if installation or a numerical assertion fails.
    clear ricemath_fluidnetwork_mex;
    pkg('prefix', prefix, archprefix);
    pkg('local_list', local_list);
    path(original_path);
    if exist(out_dir, 'dir')
        rmdir(out_dir, 's');
    end
end

%!test
%! % Given a built MEX, when packaged and installed locally, then a loaded call works.
%! test_pkg();
