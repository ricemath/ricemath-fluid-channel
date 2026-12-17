function varargout = compound_conveyance_dcm(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k)
% COMPOUND_CONVEYANCE_DCM compound conveyance dcm (C library expansion header).
% Usage: result = ricemath.fluidchannel.compound_conveyance_dcm(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k)
% Parabola x = c sqrt(y); a compound section has a floodplain on each side.
% Sediment functions use SI units.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('compound_conveyance_dcm', bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k);
end
