Plan: check matlab/ and excel-xll/ for minimum_specific_energy and standard_step_profile; add missing bindings and tests; commit per language.
min: found MATLAB and Excel bindings already in branch; added matlab/tests/test_coverage.m (header coverage + exceptions). Running octave tests next.
min: test_coverage and test_shapes pass in octave; test_step_profile needs built MEX package on path (not run here). Committing; Excel coverage test not added yet.
min: added tests/excel_xll_coverage.rs; running it with cargo (offline).
min: excel coverage test passes (2/2). Committing; stopping here.
