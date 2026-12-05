function varargout = v_notch_weir_head(angle, discharge, cd, g)
% V_NOTCH_WEIR_HEAD V-notch weir head.
% Usage: result = ricemath.fluidchannel.v_notch_weir_head(angle, discharge, cd, g)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: angle, discharge, cd, g; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('v_notch_weir_head', angle, discharge, cd, g);
end
