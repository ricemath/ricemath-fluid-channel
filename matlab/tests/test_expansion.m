function test_expansion()
    % TEST_EXPANSION Parabola, compound-section and sediment bindings.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the reference tables of the Rust tests, when each listed function is
%! % called in f64 and f32, then it agrees with the table as the Rust tests require.
%! % Columns of the table that are the inputs of each function.
%! columns = struct('parabola_area', 1:2, 'parabola_wetted_perimeter', 1:2, ...
%!     'parabola_top_width', 1:2, 'parabola_hydraulic_radius', 1:2, ...
%!     'compound_flow_area', 1:6, 'compound_wetted_perimeter', 1:6, ...
%!     'compound_top_width', 1:6, 'compound_hydraulic_radius', 1:6, ...
%!     'compound_conveyance_dcm', 1:9, 'compound_conveyance_scm', 1:9, ...
%!     'shields_parameter', [1, 3:6], 'critical_shear_stress', 2:6, ...
%!     'bedload_mpm', 1:6, 'bedload_eb', 1:7);
%! [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list-expansion');
%! assert(status, 0);
%! assert(sort(strsplit(strtrim(listed))), sort(fieldnames(columns)'));
%! seen = struct();
%! for file = {'tests/data/shapes.tsv', 'tests/data/sediment.tsv'}
%!     rows = strsplit(strtrim(fileread(file{1})), '\n');
%!     rows = rows(~strncmp(rows, '#', 1));
%!     for index = 2:numel(rows)
%!         fields = strsplit(rows{index}, '\t');
%!         name = fields{1};
%!         args = num2cell(str2double(fields(1 + columns.(name))));
%!         expected = str2double(fields{end});
%!         call = str2func(['ricemath.fluidchannel.', name]);
%!         assert(call(args{:}), expected, 1e-12 * abs(expected));
%!         narrow = call(single(args{1}), args{2:end});
%!         assert(isa(narrow, 'single'));
%!         assert(double(narrow), expected, 1e-5 * abs(expected));
%!         seen.(name) = true;
%!     end
%! end
%! assert(numel(fieldnames(seen)), 14);

%!test
%! % Given an array input and a bad input, when a function is called, then the
%! % output has the input shape and the error names the C field.
%! area = ricemath.fluidchannel.parabola_area(1.5, [1, 4]);
%! assert(size(area), [1, 2]);
%! assert(area(2), 16, 1e-12);
%! [value, fault] = ricemath.fluidchannel.parabola_area(0, 4);
%! assert(isempty(value));
%! assert(fault.kind_name, 'invalid_input');
%! assert(fault.field, 'c');
