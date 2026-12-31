function varargout = culvert_outlet_control_discharge(culvert, headwater, k, g, outlet_depth, slope)
% CULVERT_OUTLET_CONTROL_DISCHARGE Outlet-control discharge in volume/time units.
% Usage: result = ricemath.fluidchannel.culvert_outlet_control_discharge(culvert, headwater, k, g, outlet_depth, slope)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: culvert, headwater, k, g, outlet_depth, slope; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('culvert_outlet_control_discharge', culvert, headwater, k, g, outlet_depth, slope);
end
