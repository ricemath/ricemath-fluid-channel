function result = profile_class(section, depth, discharge, n, slope, k, g)
<<<<<<< HEAD
% PROFILE_CLASS Profile class code: M1 M2 M3 S1 S2 S3 C1 C3 H2 H3 A2 A3 are 0 through 11.
=======
% PROFILE_CLASS Profile class numbered 0 through 11: M1 M2 M3 S1 S2 S3 C1 C3 H2 H3 A2 A3.
>>>>>>> origin/dev-001
% Usage: result = ricemath.fluidchannel.profile_class(section, depth, discharge, n, slope, k, g)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, depth, discharge, n, slope, k, g; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidchannel_call('profile_class', section, depth, discharge, n, slope, k, g);
end
