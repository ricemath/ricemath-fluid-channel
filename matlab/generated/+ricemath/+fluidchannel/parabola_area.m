function varargout = parabola_area(c, depth)
% PARABOLA_AREA parabola area (C library expansion header).
% Usage: result = ricemath.fluidchannel.parabola_area(c, depth)
% Parabola x = c sqrt(y); a compound section has a floodplain on each side.
% Sediment functions use SI units.
% Output: real array, input broadcast shape; single inputs select f32.
% Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_fluidchannel_call('parabola_area', c, depth);
end
