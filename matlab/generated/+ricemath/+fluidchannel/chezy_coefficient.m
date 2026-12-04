function result = chezy_coefficient(section, depth, discharge, slope)
<<<<<<< HEAD
% CHEZY_COEFFICIENT Chezy coefficient from discharge.
=======
% CHEZY_COEFFICIENT Chezy coefficient.
>>>>>>> origin/dev-001
% Usage: result = ricemath.fluidchannel.chezy_coefficient(section, depth, discharge, slope)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, depth, discharge, slope; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidchannel_call('chezy_coefficient', section, depth, discharge, slope);
end
