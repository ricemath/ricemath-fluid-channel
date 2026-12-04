function varargout = critical_depth(section, discharge, g)
% CRITICAL_DEPTH Critical depth in length units.
% Usage: [result, err] = ricemath.fluidchannel.critical_depth(section, discharge, g)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, discharge, g; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('critical_depth', section, discharge, g);
end
