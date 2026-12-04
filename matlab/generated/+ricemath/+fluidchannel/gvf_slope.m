function varargout = gvf_slope(section, depth, discharge, n, slope, k, g)
% GVF_SLOPE Dimensionless depth gradient along the flow.
% Usage: [result, err] = ricemath.fluidchannel.gvf_slope(section, depth, discharge, n, slope, k, g)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, depth, discharge, n, slope, k, g; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('gvf_slope', section, depth, discharge, n, slope, k, g);
end
