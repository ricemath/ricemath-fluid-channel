function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package entirely below out_dir.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = output_path(out_dir);
    mex_file = canonicalize_file_name(mex_file);
    assert(exist(mex_file, 'file') == 3, 'A compiled MEX file is required');
    assert(~strcmp(out_dir, root) && ~strncmp(out_dir, [root, filesep], numel(root) + 1), ...
           'Package output must be outside the repository');
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    description = fileread(fullfile(root, 'matlab/pkg/DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    cargo_version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, cargo_version{1}), 'Package and Cargo versions must agree');
    name = ['ricemath-fluidchannel-', version{1}];
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    package = fullfile(staging, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab/src/*'), inst);
    copyfile(fullfile(root, 'matlab/generated/+ricemath/+fluidchannel/*.m'), ...
             fullfile(inst, '+ricemath', '+fluidchannel'));
    copyfile(mex_file, inst);
    copyfile(fullfile(root, 'matlab/pkg/DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    quote = char(39);
    generator = fullfile(root, 'tools/matlab/gen_mex.py');
    quoted = [quote, strrep(generator, quote, [quote, '"', quote, '"', quote]), quote];
    command = ['python3 -I ', quoted, ' --list'];
    [status, names] = system(command);
    assert(status == 0, 'Cannot list generated functions');
    stream = fopen(fullfile(package, 'INDEX'), 'w');
    assert(stream >= 0, 'Cannot write package INDEX');
    close_index = onCleanup(@() fclose(stream));
    fprintf(stream, 'ricemath-fluidchannel >> Open-channel hydraulics\nHydraulics\n');
    for entry = strsplit(strtrim(names))
        fprintf(stream, ' ricemath.fluidchannel.%s\n', entry{1});
    end
    [status, names] = system(['python3 -I ', quoted, ' --list-expansion']);
    assert(status == 0, 'Cannot list expansion functions');
    for entry = strsplit(strtrim(names))
        fprintf(stream, ' ricemath.fluidchannel.%s\n', entry{1});
    end
    % Hand-written wrappers in matlab/src (not produced by the generator).
    fprintf(stream, ' ricemath.fluidchannel.standard_step_profile\n');
    clear close_index;
    archive = fullfile(out_dir, [name, '.tar.gz']);
    tar(archive, {name}, staging);
end

function resolved = output_path(folder)
    % Resolve existing ancestors so a symlink cannot stage inside the checkout.
    resolved = make_absolute_filename(folder);
    suffix = '';
    while ~exist(resolved, 'dir')
        [parent, name, extension] = fileparts(resolved);
        assert(~strcmp(parent, resolved), 'No existing output ancestor');
        suffix = fullfile([name, extension], suffix);
        resolved = parent;
    end
    resolved = fullfile(canonicalize_file_name(resolved), suffix);
end
