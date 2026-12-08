Feature: the pyrmathfluidchannel wheel uses the compiled pyo3 module

  Scenario: installed wheel uses the pyo3 module
    Given the wheel built from the head and installed in a fresh virtual environment
    When import pyrmathfluidchannel runs
    Then pyrmathfluidchannel._native_pyo3 is the compiled module in use

  Scenario: fallback to the ctypes layer
    Given the import of _native_pyo3 is blocked
    When import pyrmathfluidchannel runs
    Then the ctypes layer is in use and the fixture replay still passes

  Scenario: stubs match both layers
    Given the ctypes layer, the pyo3 module and the .pyi stubs
    When their public names are compared
    Then each name exists in all three with the same signature and the same error classes

  Scenario: wheel holds both layers
    Given the wheel built by maturin from python/pyproject.toml
    When its file list is read
    Then it holds one abi3 _native_pyo3 extension and the ctypes layer files

  Scenario: workflow builds without publish
    Given .github/workflows/wheels.yml
    When it is parsed
    Then it builds with maturin-action for the same platforms as before, with no publish step and no secrets

  Scenario: docs name the compiled module
    Given docs/python.md
    When it is read
    Then it says that the wheel uses the compiled pyo3 module and that the ctypes layer is the fallback
