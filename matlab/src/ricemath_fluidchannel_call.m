function [result, err] = ricemath_fluidchannel_call(name, varargin)
    % RICEMATH_FLUIDCHANNEL_CALL Dispatch with throwing or returned C errors.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_fluidchannel_mex(name, varargin{:});
    if isempty(err)
        return
    end
    numbers = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for index = 1:numel(numbers)
        if bitand(uint32(err.set), bitshift(uint32(1), index - 1)) == 0
            err = rmfield(err, numbers{index});
        end
    end
    err = rmfield(err, 'set');
    switch err.kind_name
        case 'invalid_input'
            message = ['invalid input ', err.field, ': ', err.reason];
        case 'out_of_range'
            message = ['out of range ', err.field, ': ', err.reason];
        case 'no_value'
            message = ['no value: ', err.reason];
        case 'no_convergence'
            message = ['no convergence: ', err.reason];
        otherwise
            message = [strrep(err.kind_name, '_', ' '), ': ', err.reason];
    end
    err.message = message;
    if nargout < 2
        error(['ricemath:fluidchannel:', err.kind_name], '%s', message);
    end
end
