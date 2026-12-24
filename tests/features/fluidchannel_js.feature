# Scenarios proved by node --test wasm/tests/uncertain.mjs (and wasm/tests/readme.mjs for the documents).
Feature: Measured inputs in JavaScript
  Scenario: Plain JavaScript calls remain unchanged
    Given baseline numeric calls for every in-scope JavaScript function
    When the existing names run with plain arguments
    Then signatures, plain-first declarations, errors, return types and result bits are unchanged

  Scenario: JavaScript matches uncertainty references
    Given tests/data/uncertain_reference.tsv and mixed numeric and measured inputs
    When each JavaScript function runs
    Then value matches the plain result bit for bit and value, stdDev and gradient agree with the reference

  Scenario: JavaScript rejects invalid inputs
    Given a RiceMath Uncertain object, a bad stdDev or a nominal point rejected by the core
    When the function runs
    Then it reports the reason, names std_dev for invalid deviations and explains correlation loss

  Scenario: JavaScript reports input limits
    Given an in-range nominal input whose two-standard-deviation interval leaves its range
    When the function runs
    Then it returns the full result and names the input in the warnings array and console.warn

  Scenario: JavaScript preserves corner gradients
    Given a nearby seam
    When the calculation runs
    Then the result carries near_limit and the whole gradient comes from one slope set

  Scenario: JavaScript reports unavailable outputs
    Given a seam where the only output has no standard deviation
    When the calculation runs
    Then the call raises an error with the reason

  Scenario: JavaScript documents both call forms
    Given the JavaScript README and user page
    When their examples and page checks run
    Then plain usage precedes uncertainty and the independence assumption and the gradient formula are stated

  Scenario: JavaScript integration passes
    Given the changed head
    When affected importer tests and tools/gate.sh run offline
    Then tests pass and the gate exits 0 with GATE GREEN last
