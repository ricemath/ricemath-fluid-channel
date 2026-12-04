function result = standard_step_depth(section, reach, depth, dx)
% STANDARD_STEP_DEPTH Standard-step depth in length units.
% Usage: result = ricemath.fluidchannel.standard_step_depth(section, reach, depth, dx)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, reach, depth, dx; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidchannel_call('standard_step_depth', section, reach, depth, dx);
end
