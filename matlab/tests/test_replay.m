function test_replay(errors_only)
    % TEST_REPLAY Compare public wrappers with the native Rust result stream.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        errors_only = false;
    end
    started = tic;
    path = getenv('RICEMATH_FLUID_CHANNEL_RESULTS');
    assert(~isempty(path), 'RICEMATH_FLUID_CHANNEL_RESULTS must name the native results file');
    rows = strsplit(strtrim(fileread(path)), '\n');
    source = fileread('wasm/src/lib.rs');
    names = regexp(source, '\n    [0-9]+, c"([^"]+)"', 'tokens');
    names = cellfun(@(item) item{1}, names, 'UniformOutput', false);
    bound = ricemath_fluidchannel_mex('functions');
    seen = false(2, numel(names));
    kinds = false(2, 4);
    count = 0;
    replayed = 0;
    unbound_count = 0;
    differences = 0;
    ending = [];
    for line = 1:numel(rows)
        if strncmp(rows{line}, 'END ', 4)
            assert(isempty(ending) && line == numel(rows), 'END must occur once, last');
            assert(~isempty(regexp(rows{line}, '^END [0-9]+$', 'once')), 'Invalid END');
            ending = str2double(rows{line}(5:end));
            continue
        end
        [fields, precision, id, status] = read_row(rows{line}, numel(names));
        name = names{id};
        seen(precision, id) = true;
        count = count + 1;
        if ~ismember(name, bound)
            unbound_count = unbound_count + 1;
            continue
        end
        kind = mod(status, 256);
        if errors_only && (kind == 0 || kinds(precision, kind))
            continue
        end
        args = from_bits(fields{5});
        casts = {@double, @single};
        args = casts{precision}(args);
        inputs = wrapper_inputs(id, args);
        try
            [value, err] = feval(['ricemath.fluidchannel.', name], inputs{:});
            check_result(value, err, fields);
            if errors_only
                check_throw(name, inputs, err);
                kinds(precision, kind) = true;
            end
        catch fault
            differences = differences + 1;
            if differences <= 10
                fprintf('line %d %s (%s): %s\n', line, name, fields{4}, fault.message);
            end
        end
        replayed = replayed + 1;
    end
    assert(isscalar(ending) && count == ending, 'END count differs from R count');
    check_coverage(names, bound, seen);
    if errors_only
        assert(all(all(kinds(:, 1:3))) && ~any(kinds(:, 4)), 'Fixture error kinds changed');
    end
    fprintf('MATLAB replay: %d R lines, %d replayed, %d unbound, %d differences; %.3f s\n', ...
            count, replayed, unbound_count, differences, toc(started));
    assert(differences == 0, 'Native fixture replay differs');
end

function [fields, precision, id, status] = read_row(row, count)
    % Validate the native stream schema before dispatching any wrapper.
    fields = strsplit(row, '\t');
    if numel(fields) ~= 8 || ~strcmp(fields{1}, 'R')
        error('Invalid R columns');
    end
    precision = find(strcmp(fields{2}, {'f64', 'f32'}));
    id = str2double(fields{3}) + 1;
    status = str2double(fields{7});
    if ~isscalar(precision) || id < 1 || id > count || id ~= fix(id) || ...
            ~isfinite(status) || status < 0 || status ~= fix(status)
        error('Invalid precision, function id or status');
    end
end

function values = from_bits(text)
    % Decode each u64 in two exact halves, retaining NaN payloads.
    if strcmp(text, '-')
        values = [];
        return
    end
    if isempty(regexp(text, '^[0-9a-f]{16}(,[0-9a-f]{16})*$', 'once'))
        error('Invalid hexadecimal bits');
    end
    halves = uint64(sscanf(strrep(text, ',', ''), '%8x'));
    bits = bitor(bitshift(halves(1:2:end), 32), halves(2:2:end));
    values = reshape(typecast(bits, 'double'), 1, []);
end

function inputs = wrapper_inputs(id, args)
    % Restore the public records from the native producer's flat ABI inputs.
    if ismember(id, [10, 11])
        fields = {'diameter', 'span', 'rise', 'length', 'n', 'entrance_loss', 'barrel'};
    elseif ismember(id, [24:27, 38:40])
        inputs = num2cell(args);
        return
    elseif id == 34
        % standard_step_profile: section(5), reach(5), depth, station count m, m stations,
        % then m output slots that the wrapper does not take.
        section = cell2struct(num2cell(args(1:5)), {'width', 'bottom_width', 'side_slope', ...
                                                    'diameter', 'kind'}, 2);
        reach = cell2struct(num2cell(args(6:10)), {'discharge', 'n', 'slope', 'k', 'g'}, 2);
        m = args(12);
        inputs = {section, reach, args(11), args(13:12 + m)};
        return
    else
        fields = {'width', 'bottom_width', 'side_slope', 'diameter', 'kind'};
    end
    count = numel(fields);
    inputs = {cell2struct(num2cell(args(1:count)), fields, 2)};
    if ismember(id, [8, 9])
        reach = {'discharge', 'n', 'slope', 'k', 'g'};
        inputs{2} = cell2struct(num2cell(args(6:10)), reach, 2);
        count = 10;
    end
    inputs = [inputs, num2cell(args(count + 1:end))];
end

function check_result(value, err, fields)
    % Compare statuses, every result bit (including NaNs), and the detail field.
    status = 0;
    field = '-';
    if ~isempty(err)
        status = err.status;
        if ~isempty(err.field)
            field = err.field;
        end
        if ~isempty(value) || ~ischar(err.reason) || isempty(err.reason)
            error('Invalid error result or reason');
        end
    end
    expected = from_bits(fields{6});
    if status ~= str2double(fields{7}) || ~strcmp(field, fields{8}) || ...
            ~isequal(typecast(double(value(:)), 'uint64'), typecast(expected(:), 'uint64'))
        error('Status, result bits or detail field differs');
    end
end

function check_throw(name, inputs, err)
    % Check each fixture error kind in both public output forms.
    caught = false;
    try
        feval(['ricemath.fluidchannel.', name], inputs{:});
    catch fault
        caught = true;
        assert(fault.identifier, ['ricemath:fluidchannel:', err.kind_name]);
        assert(fault.message, err.message);
    end
    assert(caught, 'Single-output error did not throw');
    prefixes = {'invalid input ', 'out of range ', 'no value', 'no convergence'};
    kind = mod(err.status, 256);
    assert(err.kind_name, {'invalid_input', 'out_of_range', 'no_value', 'no_convergence'}{kind});
    assert(err.message, [prefixes{kind}, err.field, ': ', err.reason]);
    assert(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'message'; 'field'; 'reason'}));
end

function check_coverage(names, bound, seen)
    % Freeze the producer/binding gaps by name so additions require an explicit update.
    unbound = {'culvert_full_flow_discharge', 'culvert_outlet_control_discharge', ...
               'energy_discharge', 'max_discharge_at_energy', ...
               'profile_class'};
    assert(setdiff(names, bound), unbound);
    assert(isempty(setdiff(bound, names)), 'Bound function absent from producer');
    assert(all(seen(:)), 'Function or precision has no native rows');
    fprintf('Functions without rows: none; without bindings: %s\n', strjoin(unbound, ', '));
end

%!test
%! % Given native results, when replayed through wrappers, then bits/status/field agree.
%! test_replay();

%!test
%! % Given no results variable, when replay starts, then the failure names the variable.
%! saved = getenv('RICEMATH_FLUID_CHANNEL_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_FLUID_CHANNEL_RESULTS', saved));
%! setenv('RICEMATH_FLUID_CHANNEL_RESULTS', '');
%! fail('test_replay()', 'RICEMATH_FLUID_CHANNEL_RESULTS');
%! clear restore
