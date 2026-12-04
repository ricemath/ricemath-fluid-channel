function varargout = chezy_discharge(section, depth, c, slope)
% CHEZY_DISCHARGE Chezy discharge in volume/time units.
% Usage: [result, err] = ricemath.fluidchannel.chezy_discharge(section, depth, c, slope)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, depth, c, slope; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('chezy_discharge', section, depth, c, slope);
end
