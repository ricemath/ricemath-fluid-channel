# Scenarios proved by python/tests/test_bdd_fluidchannel_python.py (plain test functions: pytest-bdd is not used here).
Feature: Uncertain numbers in Python
  Scenario: Plain Python compatibility
    Given plain arguments for every in-scope Python function
    When the existing API runs
    Then signatures, results and bits are unchanged, attributes are read only after a nonnumeric argument and no number package is imported

  Scenario: Mixed Python arguments
    Given an offline number class with nominal, std_dev and arithmetic operators
    When any scalar argument or combination is replaced in its position
    Then each result is value + sum of g[i] * (x[i] - x[i].nominal) and agrees with tests/data/uncertain_reference.tsv

  Scenario: Python correlation survives calls
    Given correlated inputs with a covariance method and one shared input used in two calls
    When the caller subtracts the results
    Then C receives the correlation matrix and the difference has the combined-derivative deviation, zero for identical calls

  Scenario: Python near limit
    Given a C near_limit note at an input limit
    When Python returns the result
    Then NearLimitWarning, derived from UserWarning, names the input and the result keeps its uncertainty

  Scenario: Python unavailable outputs
    Given a C failure or an unavailable note
    When Python evaluates the function
    Then the binding error class names the input or output

  Scenario: Python rejected arguments
    Given a negative, infinite or NaN std_dev or an uncertain element in a batch array
    When Python evaluates the call
    Then the error names std_dev, and the batch array raises a type error

  Scenario: Python signatures and examples
    Given the Python stubs and user pages
    When their signatures and examples are checked
    Then each plain stub signature precedes its uncertain overload and the pages keep plain calls first

  Scenario: Python regression checks
    Given the changed head
    When the importer tests, the page checker and tools/gate.sh run offline
    Then each new test runs under one minute and the gate ends with GATE GREEN
