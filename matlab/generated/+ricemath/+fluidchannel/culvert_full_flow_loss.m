function varargout = culvert_full_flow_loss(culvert, discharge, k, g)
% CULVERT_FULL_FLOW_LOSS Full-barrel culvert head loss in length units.
% Usage: [result, err] = ricemath.fluidchannel.culvert_full_flow_loss(culvert, discharge, k, g)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: culvert, discharge, k, g; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('culvert_full_flow_loss', culvert, discharge, k, g);
end
