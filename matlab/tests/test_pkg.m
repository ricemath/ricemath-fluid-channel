function test_pkg(folder, archive)
    % TEST_PKG Install and exercise only the temporary packaged bindings.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 2
        check_install(folder, archive);
        return
    end
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() rmdir(folder, 's'));
    saved_path = path();
    restore_path = onCleanup(@() path(saved_path));
    paths = strsplit(saved_path, pathsep);
    paths = cellfun(@make_absolute_filename, paths, 'UniformOutput', false);
    path(strjoin(paths, pathsep));
    addpath(fullfile(root, 'matlab/pkg'));
    archive = build_pkg(fullfile(folder, 'build'), which('ricemath_fluidchannel_mex'));
    assert(exist(archive, 'file'), 2);
    entries = dir(fullfile(folder, 'build'));
    entries = entries(~ismember({entries.name}, {'.', '..'}));
    assert({entries.name}, {'ricemath-fluidchannel-0.1.2.tar.gz'});
    extracted = fullfile(folder, 'inspect');
    untar(archive, extracted);
    package = fullfile(extracted, 'ricemath-fluidchannel-0.1.2');
    wrappers = fullfile(package, 'inst', '+ricemath', '+fluidchannel');
    for entry = {'flow_area', 'energy_discharge', 'culvert_full_flow_discharge', ...
                 'culvert_outlet_control_discharge', 'max_discharge_at_energy', ...
                 'standard_step_profile'}
        assert(exist(fullfile(wrappers, [entry{1}, '.m']), 'file'), 2);
    end
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package, license{1})), fileread(fullfile(root, license{1})));
    end
    assert(fileread(fullfile(package, 'COPYING')), fileread(fullfile(root, 'LICENSE-MIT')));
    index_text = fileread(fullfile(package, 'INDEX'));
    for entry = ricemath_fluidchannel_mex('functions')
        assert(~isempty(strfind(index_text, [' ricemath.fluidchannel.', entry{1}])));
    end

    % A separate interpreter isolates package settings and cached checkout functions.
    program = sprintf('addpath(''%s''); test_pkg(''%s'', ''%s'');', ...
                      fullfile(root, 'matlab/tests'), folder, archive);
    quote = char(39);
    quoted = [quote, strrep(program, quote, [quote, '"', quote, '"', quote]), quote];
    [status, output] = system(['octave --no-gui --no-window-system --norc --quiet --eval ', ...
                               quoted]);
    assert(status == 0, output);
end

function check_install(folder, archive)
    pkg('prefix', fullfile(folder, 'install'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    cleanup = onCleanup(@() pkg('uninstall', '-local', 'ricemath-fluidchannel'));
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-fluidchannel');
    gateway = which('ricemath_fluidchannel_mex');
    assert(strncmp(gateway, folder, numel(folder)), 'MEX must come from installed package');
    wrapper = which('ricemath.fluidchannel.flow_area');
    assert(strncmp(wrapper, folder, numel(folder)), 'Wrapper must come from installed package');
    assert(ricemath.fluidchannel.flow_area(struct('kind', 0, 'width', 3), 2), 6);
    clear cleanup;
    assert(isempty(pkg('list', 'ricemath-fluidchannel')));
end

%!test
%! % Given a built MEX, when a temporary package is installed and loaded, then it works alone.
%! test_pkg();
