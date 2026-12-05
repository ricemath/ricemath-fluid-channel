function test_pkg()
    % TEST_PKG Install and exercise only the temporary packaged bindings.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    saved_path = path();
    [prefix, archprefix] = pkg('prefix');
    list = pkg('local_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_package(folder, saved_path, prefix, archprefix, list));
    pkg('prefix', fullfile(folder, 'install'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    addpath(fullfile(root, 'matlab/pkg'));
    archive = build_pkg(fullfile(folder, 'build'), which('ricemath_fluidchannel_mex'));
    assert(exist(archive, 'file'), 2);
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
            fileparts(which('ricemath_fluidchannel_mex')));
    clear ricemath_fluidchannel_mex ricemath_fluidchannel_call;
    pkg('load', 'ricemath-fluidchannel');
    gateway = which('ricemath_fluidchannel_mex');
    assert(strncmp(gateway, folder, numel(folder)), 'MEX must come from installed package');
    wrapper = which('ricemath.fluidchannel.flow_area');
    assert(strncmp(wrapper, folder, numel(folder)), 'Wrapper must come from installed package');
    assert(ricemath.fluidchannel.flow_area(struct('kind', 0, 'width', 3), 2), 6);
    pkg('uninstall', '-local', 'ricemath-fluidchannel');
    assert(isempty(pkg('list', 'ricemath-fluidchannel')));
end

function restore_package(folder, saved_path, prefix, archprefix, list)
    packages = pkg('list', 'ricemath-fluidchannel');
    if ~isempty(packages) && strncmp(packages{1}.dir, folder, numel(folder))
        pkg('uninstall', '-local', 'ricemath-fluidchannel');
    end
    clear ricemath_fluidchannel_mex ricemath_fluidchannel_call;
    path(saved_path);
    pkg('prefix', prefix, archprefix);
    pkg('local_list', list);
    rmdir(folder, 's');
end

%!test
%! % Given a built MEX, when a temporary package is installed and loaded, then it works alone.
%! test_pkg();
