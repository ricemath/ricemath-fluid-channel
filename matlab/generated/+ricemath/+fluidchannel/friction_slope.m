function varargout = friction_slope(section, depth, discharge, n, k)
% FRICTION_SLOPE Dimensionless Manning friction slope.
% Usage: [result, err] = ricemath.fluidchannel.friction_slope(section, depth, discharge, n, k)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, depth, discharge, n, k; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('friction_slope', section, depth, discharge, n, k);
end
