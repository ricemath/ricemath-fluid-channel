<<<<<<< HEAD
function result = mean_boundary_shear_stress(section, depth, slope, density, g)
% MEAN_BOUNDARY_SHEAR_STRESS C export of `mean_boundary_shear_stress`.
=======
function varargout = mean_boundary_shear_stress(section, depth, slope, density, g)
% MEAN_BOUNDARY_SHEAR_STRESS Mean boundary shear stress.
>>>>>>> origin/dev-001
% Usage: result = ricemath.fluidchannel.mean_boundary_shear_stress(section, depth, slope, density, g)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, depth, slope, density, g; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
<<<<<<< HEAD
    result = ricemath_fluidchannel_call('mean_boundary_shear_stress', section, depth, slope, density, g);
=======
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('mean_boundary_shear_stress', section, depth, slope, density, g);
>>>>>>> origin/dev-001
end
