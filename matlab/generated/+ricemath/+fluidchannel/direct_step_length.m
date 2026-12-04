function varargout = direct_step_length(section, reach, depth_start, depth_end, steps)
% DIRECT_STEP_LENGTH Direct-step profile length in length units; a circular profile above the diameter returns code 1 alone with detail field depth.
% Usage: [result, err] = ricemath.fluidchannel.direct_step_length(section, reach, depth_start, depth_end, steps)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, reach, depth_start, depth_end, steps; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('direct_step_length', section, reach, depth_start, depth_end, steps);
end
