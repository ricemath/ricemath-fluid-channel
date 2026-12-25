function test_coverage()
    % TEST_COVERAGE Each plain C function in the header has a MATLAB wrapper, or a listed reason.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the C header, when each plain function name is looked up in the MATLAB folder,
%! % then it has a wrapper file, or it is in the exceptions list with a reason.
%! header = fileread('capi/include/ricemath_fluidchannel.h');
%! tokens = regexp(header, 'rm_fluidchannel_([a-z0-9_]+)\(', 'tokens');
%! names = unique(cellfun(@(t) t{1}, tokens, 'UniformOutput', false));
%! plain = names(cellfun(@(n) isempty(regexp(n, '(_f32|_u|_propagate)$', 'once')), names));
%! exceptions = { ...
%!   'culvert_full_flow_discharge', 'not in the generated MATLAB API (docs/matlab.md, not written yet); see the known-gaps note there'; ...
%!   'culvert_outlet_control_discharge', 'not in the generated MATLAB API (docs/matlab.md, not written yet); see the known-gaps note there'; ...
%!   'energy_discharge', 'not in the generated MATLAB API (docs/matlab.md, not written yet); see the known-gaps note there'; ...
%!   'max_discharge_at_energy', 'not in the generated MATLAB API (docs/matlab.md, not written yet); see the known-gaps note there'; ...
%!   'profile_class', 'integer class code; the generator lists it as skipped (test_shapes)'; ...
%!   'error_kind', 'error code helper, not a hydraulic function'; ...
%!   'error_kind_name', 'error name helper, not a hydraulic function'};
%! missing = {};
%! for k = 1:numel(plain)
%!   n = plain{k};
%!   has = exist(['matlab/generated/+ricemath/+fluidchannel/' n '.m'], 'file') == 2 || ...
%!         exist(['matlab/src/+ricemath/+fluidchannel/' n '.m'], 'file') == 2;
%!   if ~has && ~any(strcmp(exceptions(:,1), n))
%!     missing{end+1} = n;
%!   end
%! end
%! assert(isempty(missing), ['MATLAB folder has no function for: ' strjoin(missing, ', ')]);
%! assert(exist('matlab/generated/+ricemath/+fluidchannel/minimum_specific_energy.m', 'file') == 2);
%! assert(exist('matlab/src/+ricemath/+fluidchannel/standard_step_profile.m', 'file'), 2);
