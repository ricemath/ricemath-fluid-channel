function varargout = rectangular_weir_head(width, discharge, cd, g)
% RECTANGULAR_WEIR_HEAD Rectangular weir head in length units.
% Usage: [result, err] = ricemath.fluidchannel.rectangular_weir_head(width, discharge, cd, g)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: width, discharge, cd, g; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('rectangular_weir_head', width, discharge, cd, g);
end
