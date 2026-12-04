function result = critical_slope(section, discharge, n, k, g)
% CRITICAL_SLOPE Dimensionless critical bed slope.
% Usage: result = ricemath.fluidchannel.critical_slope(section, discharge, n, k, g)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, discharge, n, k, g; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidchannel_call('critical_slope', section, discharge, n, k, g);
end
