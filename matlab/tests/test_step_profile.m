function test_step_profile()
    % TEST_STEP_PROFILE Hand-written standard_step_profile binding checks.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given a reach and stations, when standard_step_profile runs, then each depth equals
%! % the depth of a loop of standard_step_depth calls over the same distances.
%! section = struct('kind', 0, 'width', 3);
%! reach = struct('discharge', 2, 'n', 0.03, 'slope', 1e-3, 'k', 1, 'g', 9.80665);
%! stations = [100 200 300];
%! depths = ricemath.fluidchannel.standard_step_profile(section, reach, 1, stations);
%! assert(size(depths), size(stations));
%! y = 1; last = 0;
%! for i = 1:numel(stations)
%!     y = ricemath.fluidchannel.standard_step_depth(section, reach, y, stations(i) - last);
%!     last = stations(i);
%!     assert(depths(i), y, 1e-12 * max(1, abs(y)));
%! end

%!error <stations must not be empty>
%! % Given an empty station list, when standard_step_profile runs, then the caller gets an error.
%! section = struct('kind', 0, 'width', 3);
%! reach = struct('discharge', 2, 'n', 0.03, 'slope', 1e-3, 'k', 1, 'g', 9.80665);
%! ricemath.fluidchannel.standard_step_profile(section, reach, 1, []);
