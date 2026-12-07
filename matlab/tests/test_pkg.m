function test_pkg(out_dir)
    % TEST_PKG Isolate pkg settings in a child process and clean temporary files.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 1
        install_package(out_dir);
        return
    end
    original_path = path();
    restore_path = onCleanup(@() path(original_path));
    addpath(fullfile(pwd(), 'matlab', 'pkg'));
    out_dir = tempname(outside_temp_dir());
    mkdir(out_dir);
    cleanup = onCleanup(@() rmdir(out_dir, 's'));
    archive = build_pkg(out_dir, which('ricemath_fluidnetwork_mex'));
    assert(exist(archive, 'file'), 2);
    % A fresh interpreter prevents cached source wrappers from masking package files.
    expression = sprintf('addpath(''%s''); test_pkg(''%s'');', ...
                         strrep(fullfile(pwd(), 'matlab', 'tests'), '''', ''''''), ...
                         strrep(out_dir, '''', ''''''));
    command = ['octave --no-gui --no-window-system --norc --quiet --eval "', ...
               strrep(strrep(strrep(strrep(expression, '\', '\\'), ...
                                    '"', '\"'), '$', '\$'), '`', '\`'), '"'];
    [status, output] = system(command);
    assert(status == 0, 'Package subprocess failed: %s', output);
    clear cleanup;
    assert(~exist(out_dir, 'dir'));
end

function base = outside_temp_dir()
    % The builder rejects checkout output, so a repository-local TMPDIR is skipped.
    root = canonicalize_file_name(fileparts(fileparts(fileparts(mfilename('fullpath')))));
    candidates = {tempdir(), getenv('XDG_RUNTIME_DIR'), '/tmp', '/var/tmp'};
    for entry = 1:numel(candidates)
        base = canonicalize_file_name(candidates{entry});
        inside = strcmp(base, root) || strncmp(base, [root, filesep()], numel(root) + 1);
        if ~isempty(base) && ~inside && exist(base, 'dir') && writable(base)
            return
        end
    end
    error('No writable temporary folder outside the repository');
end

function ok = writable(base)
    % Probe with a folder that is removed at once.
    probe = tempname(base);
    ok = mkdir(probe);
    if ok
        rmdir(probe);
    end
end

function install_package(out_dir)
    % All package metadata and installation paths belong to this temporary tree.
    pkg('prefix', fullfile(out_dir, 'install'), fullfile(out_dir, 'arch'));
    pkg('local_list', fullfile(out_dir, 'packages'));
    archives = dir(fullfile(out_dir, '*.tar.gz'));
    assert(numel(archives), 1);
    pkg('install', '-local', fullfile(out_dir, archives(1).name));
    cleanup = onCleanup(@() pkg('uninstall', '-local', 'ricemath-fluidnetwork'));
    pkg('load', 'ricemath-fluidnetwork');
    installed = which('ricemath_fluidnetwork_mex');
    assert(strncmp(installed, out_dir, numel(out_dir)));
    wrapper = which('ricemath.fluidnetwork.reynolds');
    assert(strncmp(wrapper, out_dir, numel(out_dir)));
    value = ricemath.fluidnetwork.reynolds(1, 1, 1);
    assert(value, 4 / pi, eps * 4);
    description = fileread(fullfile('matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '(?m)^Version: ([^\n]+)', 'tokens', 'once');
    assert(ricemath.fluidnetwork.version(), version{1});
    pkg('unload', 'ricemath-fluidnetwork');
    clear cleanup;
    assert(isempty(pkg('list', 'ricemath-fluidnetwork')));
end

%!test
%! % Given a built MEX, when packaged and installed locally, then a loaded call works.
%! test_pkg();

%!test
%! % Given release metadata, when packaged, then version and copyright match the core.
%! description = fileread(fullfile('matlab', 'pkg', 'DESCRIPTION'));
%! cargo = fileread('Cargo.toml');
%! version = regexp(cargo, '(?m)^version = "([^"]+)"', 'tokens', 'once');
%! assert(~isempty(strfind(description, ['Version: ', version{1}, char(10)])));
%! license = fileread('LICENSE-MIT');
%! holder = regexp(license, '(?m)^Copyright[^\n]+', 'match', 'once');
%! assert(~isempty(strfind(description, ['Author: ', holder, char(10)])));
%! assert(~isempty(strfind(description, ['Maintainer: ', holder, char(10)])));
%! assert(~isempty(strfind(description, 'License: MIT OR Apache-2.0')));
%! assert(~isempty(strfind(description, 'Depends: octave (>= 8.0.0)')));

%!test
%! % Given an output path in the checkout, when building, then no staging is created.
%! original_path = path();
%! cleanup = onCleanup(@() path(original_path));
%! addpath(fullfile(pwd(), 'matlab', 'pkg'));
%! destination = fullfile(pwd(), 'matlab', 'pkg', 'rejected-output');
%! try
%!     build_pkg(destination, which('ricemath_fluidnetwork_mex'));
%! catch err
%!     assert(~isempty(strfind(err.message, 'outside the repository')));
%!     assert(~exist(destination, 'dir'));
%!     return
%! end
%! error('Package builder accepted a checkout output path');
