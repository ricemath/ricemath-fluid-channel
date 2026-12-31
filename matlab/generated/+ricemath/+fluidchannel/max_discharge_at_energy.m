function varargout = max_discharge_at_energy(section, energy, g)
% MAX_DISCHARGE_AT_ENERGY Maximum discharge at a given energy.
% Usage: result = ricemath.fluidchannel.max_discharge_at_energy(section, energy, g)
% Inputs use consistent length/time units; angles are radians; k is the unit factor.
% Inputs: section, energy, g; section/reach/culvert are structs with C field names.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('max_discharge_at_energy', section, energy, g);
end
