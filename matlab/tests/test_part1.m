function test_part1()
    % TEST_PART1 Exercise precision, broadcasting, errors, and wrapper coverage.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! section = struct('kind', 0, 'width', 3);
%! assert(ricemath.fluidchannel.flow_area(section, [1, 2]), [3, 6]);
%! assert(ricemath.fluidchannel.flow_area(section, [1; 2]), [3; 6]);
%! section.width = [3; 4];
%! assert(ricemath.fluidchannel.flow_area(section, [1, 2]), [3, 6; 4, 8]);
%! section.width = 3;
%! assert(isempty(ricemath.fluidchannel.flow_area(section, zeros(0, 2))));
%! assert(ricemath.fluidchannel.flow_area(section, single(2)), single(6));
%! caught = false;
%! try
%!     ricemath.fluidchannel.flow_area(section, -1);
%! catch fault
%!     caught = strcmp(fault.identifier, 'ricemath:fluidchannel:invalid_input');
%! end
%! assert(caught);

%!test
%! text = fileread('Cargo.toml');
%! version = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.fluidchannel.version(), version{1});
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(names));
%! assert(sort(ricemath_fluidchannel_mex('functions')), sort([names, {'standard_step_profile'}]));
%! for index = 1:numel(names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+fluidchannel', ...
%!                           [names{index}, '.m']), 'file'), 2);
%! end

%!test
%! % Expected bits come from one Rust fixture_results run, never from the MEX.
%! stream = fileread(getenv('RICEMATH_FLUID_CHANNEL_RESULTS'));
%! rows = strsplit(strtrim(stream), '\n');
%! wanted = {'flow_area', 'manning_discharge', 'rectangular_weir_discharge'};
%! for precision = {'f64', 'f32'}
%!     for index = 1:numel(wanted)
%!         pattern = sprintf('R\t%s\t%d\t', precision{1}, [11, 0, 23](index));
%!         row = rows{find(~cellfun('isempty', strfind(rows, pattern)), 1)};
%!         fields = strsplit(row, '\t');
%!         hex = strsplit(fields{5}, ',');
%!         bits = cellfun(@(h) uint64(hex2dec(h(1:8))) * uint64(2^32) ...
%!                        + uint64(hex2dec(h(9:16))), hex);
%!         args = typecast(bits, 'double');
%!         if strcmp(precision{1}, 'f32')
%!             args = single(args);
%!         end
%!         if index < 3
%!             section = cell2struct(num2cell(args(1:5)), ...
%!                 {'width', 'bottom_width', 'side_slope', 'diameter', 'kind'}, 2);
%!             inputs = [{section}, num2cell(args(6:end))];
%!         else
%!             inputs = num2cell(args);
%!         end
%!         value = feval(['ricemath.fluidchannel.', wanted{index}], inputs{:});
%!         expected = uint64(sscanf(fields{6}(1:8), '%x')) * uint64(2^32) ...
%!                    + uint64(sscanf(fields{6}(9:16), '%x'));
%!         assert(typecast(double(value), 'uint64'), expected);
%!     end
%! end

%!error <Integer input> ricemath.fluidchannel.flow_area(struct('kind', NaN), 1)
%!error <Incompatible broadcast> ricemath.fluidchannel.flow_area(struct('width', [1, 2]), [1, 2, 3])
%!error <Expected an input struct> ricemath.fluidchannel.flow_area(1, 1)
%!error <full real> ricemath.fluidchannel.flow_area(struct('kind', 0, 'width', 3), 1i)
