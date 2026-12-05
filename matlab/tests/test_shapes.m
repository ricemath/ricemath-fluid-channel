function test_shapes()
<<<<<<< HEAD
    % TEST_SHAPES Track C exports whose output shapes need dedicated bindings.
=======
    % TEST_SHAPES Track the deferred profile slice/buffer binding.
>>>>>>> origin/dev-001
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
<<<<<<< HEAD
%! % Given the C API exports profile buffers and an integer profile class,
%! % when skipped bindings are listed, then each unsupported output appears once.
=======
%! % Given the C API exports profiles, when skipped bindings are listed,
%! % then standard_step_profile is the sole deferred slice/buffer binding.
>>>>>>> origin/dev-001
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
