function varargout = flow_area(section, depth)
% FLOW_AREA Flow area in squared length units.
% Usage: [result, err] = ricemath.fluidchannel.flow_area(section, depth)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, depth; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('flow_area', section, depth);
end
