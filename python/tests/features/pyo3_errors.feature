Feature: pyo3 exception classes
  The compiled module pyrmathfluidchannel._native_pyo3 raises the same exception classes as the
  ctypes layer (python/pyrmathfluidchannel/_errors.py). python/tests/test_bdd_pyo3_errors.py proves
  each scenario; it has one test function for each scenario, with the same name.

  Scenario: exception classes match the ctypes layer
    Given the module built from python/pyo3
    When import pyrmathfluidchannel._native_pyo3 runs
    Then each exception class of _errors.py exists in it with the same name
    And it has the same base classes, the same fields and the same status numbers

  Scenario: each status maps to the ctypes class
    Given each C status that the ctypes layer maps to an exception
    When the matching Rust error goes through the pyo3 module
    Then the raised class has the same name and status number as the class of the ctypes layer
