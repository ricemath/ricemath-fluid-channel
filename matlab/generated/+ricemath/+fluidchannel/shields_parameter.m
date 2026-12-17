function varargout = shields_parameter(shear_stress, sediment_density, water_density, grain_diameter, g)
% SHIELDS_PARAMETER shields parameter (C library expansion header).
% Usage: result = ricemath.fluidchannel.shields_parameter(shear_stress, sediment_density, water_density, grain_diameter, g)
% Parabola x = c sqrt(y); a compound section has a floodplain on each side.
% Sediment functions use SI units.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('shields_parameter', shear_stress, sediment_density, water_density, grain_diameter, g);
end
