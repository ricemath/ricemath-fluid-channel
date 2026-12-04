function result = manning_roughness(section, depth, discharge, slope, k)
<<<<<<< HEAD
% MANNING_ROUGHNESS Manning roughness from discharge.
=======
% MANNING_ROUGHNESS Manning roughness.
>>>>>>> origin/dev-001
% Usage: result = ricemath.fluidchannel.manning_roughness(section, depth, discharge, slope, k)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, depth, discharge, slope, k; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidchannel_call('manning_roughness', section, depth, discharge, slope, k);
end
