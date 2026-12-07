Feature: pyo3 module has the public functions of the ctypes layer

  Scenario: every ctypes public name exists in the pyo3 module with the same signature
    Given the public function names of the ctypes layer and the pyo3 module
    When they are compared with inspect.signature
    Then each name exists in both with the same parameter names, kinds and defaults

  Scenario: f64 and f32 forms match
    Given each function that the ctypes layer has in f64 and f32 forms
    When the pyo3 module is checked
    Then it has both forms with the same names

  Scenario: same error class for the same bad input
    Given inputs that make the C library return each error status
    When the pyo3 function with the same name is called with the same inputs
    Then it raises the same error class with the same fields and message as the ctypes layer

  Scenario: slice inputs through the buffer protocol
    Given slice inputs as bytes, array.array and memoryview
    When they go to a pyo3 function that takes a slice
    Then the call succeeds and the result has equal bits to the ctypes call with the same values

  Scenario: GIL released around pure math
    Given a long pure-math pyo3 call on one Python thread
    When a second Python thread increments a counter during that call
    Then the counter increases before the call returns
