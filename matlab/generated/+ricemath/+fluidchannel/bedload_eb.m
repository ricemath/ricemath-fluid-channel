function varargout = bedload_eb(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, viscosity)
% BEDLOAD_EB bedload eb (C library expansion header).
% Usage: result = ricemath.fluidchannel.bedload_eb(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, viscosity)
% Parabola x = c sqrt(y); a compound section has a floodplain on each side.
% Sediment functions use SI units.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('bedload_eb', shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, viscosity);
end
