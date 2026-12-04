function result = wetted_perimeter(section, depth)
% WETTED_PERIMETER Wetted perimeter in length units.
% Usage: result = ricemath.fluidchannel.wetted_perimeter(section, depth)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, depth; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidchannel_call('wetted_perimeter', section, depth);
end
