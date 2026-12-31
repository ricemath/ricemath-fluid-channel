function varargout = culvert_full_flow_discharge(culvert, loss, k, g)
% CULVERT_FULL_FLOW_DISCHARGE Full-barrel discharge in volume/time units.
% Usage: result = ricemath.fluidchannel.culvert_full_flow_discharge(culvert, loss, k, g)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: culvert, loss, k, g; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('culvert_full_flow_discharge', culvert, loss, k, g);
end
