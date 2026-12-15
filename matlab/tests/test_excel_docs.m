function test_excel_docs(document)
    % TEST_EXCEL_DOCS Replay each Excel page example through the MATLAB functions.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        document = fileread('docs/excel-xll.md');
    end
    table = excel_table();
    fence = '```';
    pattern = [fence, 'text\n(=FLUIDCHANNEL[^`]*|[A-Z]+[0-9]+:[^`]*)', fence, '\s*', ...
               fence, 'text\n([^`]*)', fence];
    pairs = regexp(document, pattern, 'tokens');
    seen = 0;
    for index = 1:numel(pairs)
        lines = strsplit(strtrim(pairs{index}{1}), '\n');
        expected = strtrim(pairs{index}{2});
        shown = replay(lines, table);
        assert(strcmp(shown, expected), ...
               sprintf('Excel example %d: expected "%s", got "%s"', index, expected, shown));
        seen = seen + 1;
    end
    assert(seen == size(table, 1), 'Each Excel function needs one example');
end

function shown = replay(lines, table)
    cells = struct();
    formula = '';
    for index = 1:numel(lines)
        cell_line = regexp(lines{index}, '^([A-Z]+[0-9]+:[A-Z]+[0-9]+) = (.*)$', 'tokens', 'once');
        if isempty(cell_line)
            formula = lines{index};
        else
            cells.(strrep(cell_line{1}, ':', '_')) = str2double(strsplit(cell_line{2}, ', '));
        end
    end
    parts = regexp(formula, '^=FLUIDCHANNEL\.(\w+)\((.*)\)$', 'tokens', 'once');
    assert(~isempty(parts), 'Excel example without a formula');
    row = find(strcmp(table(:, 1), parts{1}));
    assert(numel(row) == 1, ['Unknown Excel name: ', parts{1}]);
    names = strsplit(table{row, 3}, ',');
    texts = strsplit(parts{2}, ', ');
    assert(numel(names) == numel(texts), 'Wrong argument count in an Excel example');
    env = struct();
    for index = 1:numel(names)
        key = strrep(texts{index}, ':', '_');
        if isfield(cells, key)
            env.(names{index}) = cells.(key);
        else
            env.(names{index}) = str2double(texts{index});
        end
    end
    env = convert(env);
    inputs = cellfun(@(name) env.(name), strsplit(table{row, 4}, ','), 'UniformOutput', false);
    value = feval(['ricemath.fluidchannel.', table{row, 2}], inputs{:});
    shown = sprintf('%.12g', value);
end

function env = convert(env)
    if isfield(env, 'section')
        v = env.section;
        env.section = struct('width', v(1), 'bottom_width', v(2), 'side_slope', v(3), ...
                             'diameter', v(4), ...
                             'kind', v(5));
    end
    if isfield(env, 'culvert')
        v = env.culvert;
        env.culvert = struct('diameter', v(1), 'span', v(2), 'rise', v(3), 'length', v(4), ...
                             'n', v(5), 'entrance_loss', v(6), 'barrel', v(7));
    end
    if isfield(env, 'Q')
        env.discharge = env.Q;
        if isfield(env, 'n') && isfield(env, 'slope') && isfield(env, 'k') && isfield(env, 'g')
            env.reach = struct('discharge', env.Q, 'n', env.n, 'slope', env.slope, ...
                               'k', env.k, 'g', env.g);
        end
    end
    if isfield(env, 'depths')
        env.depth_start = env.depths(1);
        env.depth_end = env.depths(2);
    end
end

function table = excel_table()
    % Excel name, MATLAB name, Excel argument names, MATLAB argument names.
    lines = {
             'FLOW_AREA|flow_area|section,depth|section,depth'
             'WETTED_PERIMETER|wetted_perimeter|section,depth|section,depth'
             'TOP_WIDTH|top_width|section,depth|section,depth'
             'HYDRAULIC_RADIUS|hydraulic_radius|section,depth|section,depth'
             'CENTROID_DEPTH|centroid_depth|section,depth|section,depth'
             'FROUDE_NUMBER|froude_number|section,depth,Q,g|section,depth,discharge,g'
             'CRITICAL_DEPTH|critical_depth|section,Q,g|section,discharge,g'
             'MANNING_DISCHARGE|manning_discharge|section,depth,n,slope,k|section,depth,n,slope,k'
             'CHEZY_DISCHARGE|chezy_discharge|section,depth,c,slope|section,depth,c,slope'
             'CRITICAL_SLOPE|critical_slope|section,Q,n,k,g|section,discharge,n,k,g'
             'NORMAL_DEPTH|normal_depth|section,Q,n,slope,k|section,discharge,n,slope,k'
             'CHEZY_NORMAL_DEPTH|chezy_normal_depth|section,Q,c,slope|section,discharge,c,slope'
             'SPECIFIC_ENERGY|specific_energy|section,depth,Q,g|section,depth,discharge,g'
             'ALTERNATE_DEPTH|alternate_depth|section,depth,Q,g|section,depth,discharge,g'
             'SPECIFIC_FORCE|specific_force|section,depth,Q,g|section,depth,discharge,g'
             'SEQUENT_DEPTH|sequent_depth|section,depth,Q,g|section,depth,discharge,g'
             'JUMP_HEAD_LOSS|jump_head_loss|section,depth,Q,g|section,depth,discharge,g'
             'FRICTION_SLOPE|friction_slope|section,depth,Q,n,k|section,depth,discharge,n,k'
             'GVF_SLOPE|gvf_slope|section,depth,Q,n,slope,k,g|section,depth,discharge,n,slope,k,g'
             ['DIRECT_STEP_LENGTH|direct_step_length|section,Q,n,slope,k,g,depths,', ...
              'steps|section,reach,depth_start,depth_end,steps']
             ['STANDARD_STEP_DEPTH|standard_step_depth|section,Q,n,slope,k,g,depth,', ...
              'dx|section,reach,depth,dx']
             ['RECTANGULAR_WEIR_DISCHARGE|rectangular_weir_discharge|width,head,cd,g|', ...
              'width,head,cd,g']
             'V_NOTCH_WEIR_DISCHARGE|v_notch_weir_discharge|angle,head,cd,g|angle,head,cd,g'
             ['BROAD_CRESTED_WEIR_DISCHARGE|broad_crested_weir_discharge|width,head,', ...
              'cd,g|width,head,cd,g']
             'RECTANGULAR_WEIR_HEAD|rectangular_weir_head|width,Q,cd,g|width,discharge,cd,g'
             'CULVERT_FULL_FLOW_LOSS|culvert_full_flow_loss|culvert,Q,k,g|culvert,discharge,k,g'
             ['CULVERT_OUTLET_CONTROL_HEADWATER|culvert_outlet_control_headwater|', ...
              'culvert,Q,k,g,outlet_depth,slope|culvert,discharge,k,g,outlet_depth,', ...
              'slope']
            };
    table = cell(numel(lines), 4);
    for index = 1:numel(lines)
        table(index, :) = strsplit(lines{index}, '|');
    end
end

%!test
%! % Given the Excel page, when each example is replayed, then the shown value is the result.
%! test_excel_docs();

%!test
%! % Given one changed result, when replayed, then the check fails.
%! document = fileread('docs/excel-xll.md');
%! changed = regexprep(document, '(=FLUIDCHANNEL.FLOW_AREA\(A1:E1, 1\)\n```\n\n```text\n)', '$1x');
%! caught = false;
%! try
%!     test_excel_docs(changed);
%! catch
%!     caught = true;
%! end
%! assert(caught, 'A changed result must fail');
