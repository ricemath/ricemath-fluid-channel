function test_errors()
    % TEST_ERRORS Verify both public error forms and caller-owned details.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! section = struct('kind', 0, 'width', 3);
%! [result, err] = ricemath.fluidchannel.flow_area(section, -1);
%! assert(isempty(result));
%! assert(err.status, 513);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'depth');
%! assert(err.reason, 'must be at least 0');
%! assert(err.message, 'invalid input depth: must be at least 0');
%! assert(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'message'; 'field'; 'reason'}));
%! caught = false;
%! try
%!     ricemath.fluidchannel.flow_area(section, -1);
%! catch fault
%!     caught = strcmp(fault.identifier, ['ricemath:fluidchannel:', err.kind_name]);
%!     assert(fault.message, err.message);
%! end
%! assert(caught);
%! [result, err] = ricemath.fluidchannel.flow_area(section, 2);
%! assert(result, 6);
%! assert(isempty(err));
%! [result, err] = ricemath.fluidchannel.flow_area(section, [1, -1]);
%! assert(isempty(result));
%! assert(err.status, 513);

%!test
%! % Given fixture errors of each kind, when called in both forms, then details agree.
%! test_replay(true);

%!test
%! % Given successful empty/single/version calls, when two outputs are used, then err is empty.
%! section = struct('kind', 0, 'width', 3);
%! [value, err] = ricemath.fluidchannel.flow_area(section, zeros(0, 2));
%! assert(size(value), [0, 2]);
%! assert(isempty(err));
%! [value, err] = ricemath.fluidchannel.flow_area(section, single(2));
%! assert(value, single(6));
%! assert(isempty(err));
%! [value, err] = ricemath.fluidchannel.version();
%! assert(ischar(value) && isempty(err));
