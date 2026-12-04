function varargout = normal_depth(section, discharge, n, slope, k)
% NORMAL_DEPTH Manning normal depth in length units.
% Usage: [result, err] = ricemath.fluidchannel.normal_depth(section, discharge, n, slope, k)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, discharge, n, slope, k; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('normal_depth', section, discharge, n, slope, k);
end
