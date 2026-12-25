# Scenarios proved by perl/t/30-uncertain.t (and perl/t/20-docs.t for the document).
Feature: Measured inputs in Perl
  Scenario: Plain Perl calls remain unchanged
    Given baseline numeric calls for every in-scope Perl function
    When the existing names run with plain arguments
    Then signatures, errors, return types and result bits are unchanged

  Scenario: Perl matches uncertainty references
    Given tests/data/uncertain_reference.tsv and mixed numbers and measured records
    When the existing Perl functions run
    Then value matches the plain result bit for bit and value, std_dev and gradient agree with the reference

  Scenario: Perl rejects invalid inputs
    Given a RiceMath Uncertain object, a bad std_dev or a nominal point rejected by the core
    When the function runs
    Then the error explains correlation loss, names std_dev or keeps the core reason

  Scenario: Perl reports input limits
    Given an in-range nominal input whose two-standard-deviation interval leaves its range
    When the function runs
    Then it returns the full result and carp emits near_limit naming the input

  Scenario: Perl preserves corner gradients
    Given a nearby seam
    When the calculation runs
    Then the result carries near_limit and the whole gradient comes from one slope set

  Scenario: Perl reports unavailable outputs
    Given a seam where the only output has no standard deviation
    When the calculation runs
    Then the call raises an error with the reason

  Scenario: Perl documents both call forms
    Given docs/perl.md
    When its examples and page checks run
    Then plain usage comes first and a separate section pairs both calls

  Scenario: Perl integration passes
    Given the changed head
    When the affected importer tests and tools/gate.sh run offline
    Then they pass and the gate ends with GATE GREEN
