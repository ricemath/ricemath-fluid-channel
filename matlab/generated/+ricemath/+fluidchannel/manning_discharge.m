function varargout = manning_discharge(section, depth, n, slope, k)
% MANNING_DISCHARGE Manning discharge in volume/time units.
% Usage: [result, err] = ricemath.fluidchannel.manning_discharge(section, depth, n, slope, k)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, depth, n, slope, k; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('manning_discharge', section, depth, n, slope, k);
end
