<<<<<<< HEAD
function result = manning_roughness(section, depth, discharge, slope, k)
% MANNING_ROUGHNESS C export of `manning_roughness`.
=======
function varargout = manning_roughness(section, depth, discharge, slope, k)
% MANNING_ROUGHNESS Manning roughness.
>>>>>>> origin/dev-001
% Usage: result = ricemath.fluidchannel.manning_roughness(section, depth, discharge, slope, k)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, depth, discharge, slope, k; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
<<<<<<< HEAD
    result = ricemath_fluidchannel_call('manning_roughness', section, depth, discharge, slope, k);
=======
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('manning_roughness', section, depth, discharge, slope, k);
>>>>>>> origin/dev-001
end
