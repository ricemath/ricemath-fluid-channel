function result = ricemath_fluidchannel_call(name, varargin)
    % RICEMATH_FLUIDCHANNEL_CALL Dispatch a namespace wrapper to the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_fluidchannel_mex(name, varargin{:});
end
