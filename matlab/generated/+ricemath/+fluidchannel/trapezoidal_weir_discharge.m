<<<<<<< HEAD
function result = trapezoidal_weir_discharge(width, side_slope, head, cd, g)
% TRAPEZOIDAL_WEIR_DISCHARGE C export of `trapezoidal_weir_discharge`.
=======
function varargout = trapezoidal_weir_discharge(width, side_slope, head, cd, g)
% TRAPEZOIDAL_WEIR_DISCHARGE Trapezoidal weir discharge.
>>>>>>> origin/dev-001
% Usage: result = ricemath.fluidchannel.trapezoidal_weir_discharge(width, side_slope, head, cd, g)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: width, side_slope, head, cd, g; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
<<<<<<< HEAD
    result = ricemath_fluidchannel_call('trapezoidal_weir_discharge', width, side_slope, head, cd, g);
=======
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('trapezoidal_weir_discharge', width, side_slope, head, cd, g);
>>>>>>> origin/dev-001
end
