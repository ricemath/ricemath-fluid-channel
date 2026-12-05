function test_shapes()
    % TEST_SHAPES Track C exports whose output shapes need dedicated bindings.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the C API exports profile buffers and an integer profile class,
%! % when skipped bindings are listed, then each unsupported output appears once.
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! assert(sort(strsplit(strtrim(skipped), '\n')), ...
%!        {'profile_class', 'standard_step_profile'});
%! header = fileread('capi/include/ricemath_fluidchannel.h');
%! assert(~isempty(strfind(header, 'rm_fluidchannel_standard_step_profile(')));
%! assert(~isempty(strfind(header, 'rm_fluidchannel_standard_step_profile_f32(')));
%! assert(exist('matlab/generated/+ricemath/+fluidchannel/standard_step_profile.m', ...
%!              'file'), 0);
%! assert(exist('matlab/generated/+ricemath/+fluidchannel/profile_class.m', ...
%!              'file'), 0);
