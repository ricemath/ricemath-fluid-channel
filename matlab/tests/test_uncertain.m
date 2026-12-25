function test_uncertain()
    % TEST_UNCERTAIN Scalar measured inputs of the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function s = section(kind, p1, p2)
%!    % Section struct of the reference kind code.
%!    switch kind
%!        case 'rect'
%!            s = struct('kind', 0, 'width', p1);
%!        case 'trap'
%!            s = struct('kind', 1, 'bottom_width', p1, 'side_slope', p2);
%!        case 'tri'
%!            s = struct('kind', 2, 'side_slope', p1);
%!        otherwise
%!            s = struct('kind', 3, 'diameter', p1);
%!    end
%!endfunction

%!test
%! % Given tests/data/uncertain_reference.tsv, when the section functions run
%! % with a measured depth, then value bits match the plain call and value,
%! % std_dev and gradient agree with the reference (scenario: MATLAB matches
%! % uncertainty references).
%! rows = strsplit(strtrim(fileread('tests/data/uncertain_reference.tsv')), "\n");
%! rows = rows(~strncmp(rows, '#', 1));
%! checked = 0;
%! for index = 1:numel(rows)
%!     f = strsplit(rows{index}, "\t");
%!     if numel(f) ~= 9
%!         continue
%!     end
%!     v = str2double(f(3:end));
%!     s = section(f{2}, v(1), v(2));
%!     call = str2func(['ricemath.fluidchannel.', f{1}]);
%!     r = call(s, struct('value', v(3), 'std_dev', 0.01));
%!     plain = call(s, v(3));
%!     assert(typecast(r.value, 'uint64'), typecast(plain, 'uint64'));
%!     assert(r.gradient, v(4:6), 1e-9 * max(abs(v(4:6)), 1e-6));
%!     assert(r.std_dev, abs(v(6)) * 0.01, 1e-12);
%!     exact = call(s, struct('value', v(3), 'std_dev', 0));
%!     assert(exact.std_dev, 0);
%!     mixed = call(struct('kind', 0, 'width', struct('value', 3, 'std_dev', 0)), v(3));
%!     assert(mixed.value, call(struct('kind', 0, 'width', 3), v(3)));
%!     checked = checked + 1;
%! end
%! assert(checked, 50);

%!test
%! % Given plain numbers, when a function runs, then the result is a double
%! % and its bits are unchanged (scenario: Plain MATLAB calls remain unchanged).
%! rect = struct('kind', 0, 'width', 3);
%! r = ricemath.fluidchannel.flow_area(rect, 0.5);
%! assert(class(r), 'double');
%! assert(r, 1.5);
%! r32 = ricemath.fluidchannel.flow_area(rect, single(0.5));
%! assert(class(r32), 'single');
%! try
%!     ricemath.fluidchannel.flow_area(rect, -1);
%!     assert(false);
%! catch err
%!     assert(err.identifier, 'ricemath:fluidchannel:invalid_input');
%! end

%!test
%! % Given a struct array or a bad std_dev or a rejected point, when the
%! % function runs, then it errors (scenario: MATLAB rejects invalid inputs).
%! rect = struct('kind', 0, 'width', 3);
%! array = struct('value', {0.5, 0.6}, 'std_dev', {0.1, 0.1});
%! try
%!     ricemath.fluidchannel.flow_area(rect, array);
%!     assert(false);
%! catch err
%!     assert(~isempty(strfind(err.message, 'struct array')));
%! end
%! for bad = [-1, Inf, NaN]
%!     try
%!         ricemath.fluidchannel.flow_area(rect, ...
%!             struct('value', 0.5, 'std_dev', bad));
%!         assert(false);
%!     catch err
%!         assert(~isempty(strfind(err.message, 'std_dev')));
%!     end
%! end
%! try
%!     ricemath.fluidchannel.flow_area(rect, struct('value', -1, 'std_dev', 0.1));
%!     assert(false);
%! catch err
%!     assert(err.identifier, 'ricemath:fluidchannel:invalid_input');
%! end

%!test
%! % Given a nominal input whose two-sigma interval leaves its range, when
%! % the function runs, then it returns the result and warns near_limit
%! % (scenario: MATLAB reports input limits).
%! rect = struct('kind', 0, 'width', 3);
%! lastwarn('');
%! r = ricemath.fluidchannel.flow_area(rect, struct('value', 0.5, 'std_dev', 0.3));
%! [message, id] = lastwarn();
%! assert(id, 'ricemath:fluidchannel:near_limit');
%! assert(~isempty(strfind(message, 'depth')));
%! assert(r.value, 1.5);
%! lastwarn('');
%! ricemath.fluidchannel.flow_area(rect, struct('value', 0.5, 'std_dev', 0.01));
%! assert(lastwarn(), '');

%!test
%! % Given a seam within two deviations, when s <= 0.01 u, then near_limit
%! % and a consistent gradient; otherwise the lone output is unavailable
%! % (scenarios: MATLAB preserves corner gradients, reports unavailable).
%! rect = struct('kind', 0, 'width', 3);
%! yc = ricemath.fluidchannel.critical_depth(rect, 2, 9.81);
%! for u = [1e-6, 1e-3, 0.05]
%!     lastwarn('');
%!     r = ricemath.fluidchannel.sequent_depth(rect, ...
%!         struct('value', yc - u, 'std_dev', u), 2, 9.81);
%!     [~, id] = lastwarn();
%!     assert(id, 'ricemath:fluidchannel:near_limit');
%!     assert(r.std_dev, abs(r.gradient(3)) * u, 1e-9 * (1 + r.std_dev));
%! end
%! try
%!     ricemath.fluidchannel.alternate_depth(rect, ...
%!         struct('value', yc, 'std_dev', 0.001), 2, 9.81);
%!     assert(false);
%! catch err
%!     assert(err.identifier, 'ricemath:fluidchannel:no_value');
%! end

%!test
%! % Given the documentation, when its headings are read, then plain usage
%! % comes first and the uncertainty section states the rules (scenario:
%! % MATLAB documents both call forms).
%! text = fileread('docs/matlab.md');
%! plain = strfind(text, '## Functions');
%! extra = strfind(text, '## Measured inputs and uncertainty');
%! assert(~isempty(plain) && ~isempty(extra) && plain(1) < extra(1));
%! assert(~isempty(strfind(text, 'plain calls above do not change')));
%! assert(~isempty(strfind(text, 'independent')));
%! assert(~isempty(strfind(text, 'RiceMath Uncertain')));
