function result = hydraulic_radius(section, depth)
% HYDRAULIC_RADIUS Hydraulic radius in length units.
% Usage: result = ricemath.fluidchannel.hydraulic_radius(section, depth)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, depth; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidchannel_call('hydraulic_radius', section, depth);
end
