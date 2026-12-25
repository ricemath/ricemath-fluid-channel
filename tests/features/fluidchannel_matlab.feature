# Scenarios proved by matlab/tests/test_uncertain.m (Octave test blocks run by tools/gate.sh).
Feature: Measured inputs in MATLAB
  Scenario: Plain MATLAB calls remain unchanged
    Given baseline numeric calls for every in-scope MATLAB function
    When plain numbers pass through MEX
    Then signatures, error messages, return types and result bits are unchanged

  Scenario: MATLAB matches uncertainty references
    Given tests/data/uncertain_reference.tsv and scalar measured structs mixed with numbers
    When the generated MATLAB bindings run
    Then value matches the plain result bits and value, std_dev and ordered gradient agree with the reference

  Scenario: MATLAB rejects invalid inputs
    Given a struct array, a bad std_dev or a nominal point rejected by the core
    When the MATLAB function runs
    Then it rejects the array, names std_dev or returns the core error reason

  Scenario: MATLAB reports input limits
    Given an in-range nominal input whose two-standard-deviation interval leaves its range
    When the function runs
    Then it returns the complete result and warns near_limit naming the input

  Scenario: MATLAB preserves corner gradients
    Given a seam within two standard deviations
    When the step is at most 0.01 times the deviation
    Then near_limit is issued and the whole gradient comes from one slope set

  Scenario: MATLAB reports unavailable outputs
    Given a seam where the only output has no standard deviation
    When the function runs
    Then the call raises an error with the reason

  Scenario: MATLAB documents both call forms
    Given docs/matlab.md
    When its examples and page checks run
    Then plain usage comes first and a separate section pairs both calls

  Scenario: All present fluidchannel bindings pass the gate
    Given the changed head and docs/uncertainty-scope.md
    When the generators, importer tests and tools/gate.sh run offline
    Then no in-scope function is omitted and the gate ends with GATE GREEN
