# Scenarios proved by r/tests/testthat/test-uncertain.R (testthat blocks run by tools/gate.sh).
Feature: Uncertain numbers in R
  Scenario: Plain R compatibility
    Given plain arguments for every in-scope R function
    When the existing API runs
    Then signatures, error messages, return types and result bits are unchanged and no Imports entry is added

  Scenario: Mixed R arguments
    Given an offline S3 uncertain class with accessors and operators
    When any scalar argument or structure field is replaced in its position
    Then the output uses the class operators, keeps the plain nominal bits and agrees with tests/data/uncertain_reference.tsv

  Scenario: R correlation survives calls
    Given one uncertain input shared across two calls and correlated inputs
    When the caller subtracts the results
    Then the difference has the combined-derivative deviation, zero for identical calls

  Scenario: R near limit
    Given a C near_limit note at an input limit
    When R returns the result
    Then a classed near_limit warning names the input and the result stays uncertain

  Scenario: R unavailable outputs
    Given a point where the C function fails
    When R evaluates the function
    Then the binding error class names the function and the failure

  Scenario: R rejected arguments
    Given a negative, infinite or NaN std_dev or an uncertain batch element
    When R evaluates the call
    Then the error names std_dev or is a clear type error

  Scenario: R user examples
    Given r/README.md
    When its examples are checked
    Then the plain call comes first and a later section pairs plain and uncertain calls

  Scenario: Final binding acceptance
    Given the completed head and docs/uncertainty-scope.md
    When the generators, importer tests, page checker and tools/gate.sh run offline
    Then no in-scope R function is omitted and the gate ends with GATE GREEN
