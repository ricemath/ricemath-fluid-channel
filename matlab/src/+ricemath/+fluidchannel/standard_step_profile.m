function varargout = standard_step_profile(section, reach, depth, stations)
    % STANDARD_STEP_PROFILE Water depths at each station along a reach.
    % Hand-written: stations and depths are real vectors.
    % The generator skips this list form.
    % Usage: depths = ricemath.fluidchannel.standard_step_profile(section, reach, depth, stations)
    % Inputs use consistent length/time units; stations are distances from the start.
    % Output: depths, a vector the size of stations; single inputs select f32.
    % Errors: ricemath:fluidchannel:<C kind name>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    args = {section, reach, depth, stations};
    name = 'standard_step_profile';
    [varargout{1:max(1, nargout)}] = ...
        ricemath_fluidchannel_call(name, args{:});
end
