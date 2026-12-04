function test_shapes()
    % TEST_SHAPES Track the profile binding deferred until the C API exports it.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the C API has no profile export, when skipped bindings are listed,
%! % then standard_step_profile is the sole deferred slice/buffer binding.
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! assert(strsplit(strtrim(skipped), '\n'), {'standard_step_profile'});
%! header = fileread('capi/include/ricemath_fluidchannel.h');
%! assert(isempty(strfind(header, 'rm_fluidchannel_standard_step_profile(')));
%! assert(isempty(strfind(header, 'rm_fluidchannel_standard_step_profile_f32(')));
%! assert(exist('matlab/generated/+ricemath/+fluidchannel/standard_step_profile.m', ...
%!              'file'), 0);
