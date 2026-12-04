function varargout = chezy_normal_depth(section, discharge, c, slope)
% CHEZY_NORMAL_DEPTH Chezy normal depth in length units.
% Usage: [result, err] = ricemath.fluidchannel.chezy_normal_depth(section, discharge, c, slope)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, discharge, c, slope; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('chezy_normal_depth', section, discharge, c, slope);
end
