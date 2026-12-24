# Scenarios proved by fortran/test/replay.f90 and fortran/test/measured.f90 (fpm test), and by tests/fortran_docs.rs.
Feature: Measured inputs in Fortran
  Scenario: Plain Fortran calls remain compatible
    Given the existing Fortran example and replay test
    When they run through the same-name generic interfaces
    Then plain calls keep their output, signatures, result bits and errors

  Scenario: Fortran measured results match the reference
    Given tests/data/uncertain_reference.tsv and measured inputs
    When measured calls run with omitted and supplied correlation matrices
    Then values, deviations and gradients agree and exact inputs give zero deviation

  Scenario: Fortran rejects invalid measurements
    Given a negative, infinite or NaN deviation and an invalid nominal input
    When a measured call runs
    Then the error names std_dev for the deviation and keeps the plain reason for the nominal input

  Scenario: Fortran reports input limits
    Given an in-range input whose two-standard-deviation interval leaves its range
    When a measured call runs
    Then it succeeds and the note text names near_limit and the input

  Scenario: Fortran preserves corner propagation
    Given a nearby seam
    When the C propagation core runs
    Then the result carries near_limit from one side combination

  Scenario: Fortran exposes unavailable outputs
    Given a jump with a step larger than 0.01 u
    When the outputs are evaluated
    Then affected outputs are unavailable with a reason and a call with none left fails

  Scenario: Fortran documentation preserves the plain introduction
    Given fortran/README.md
    When tests/fortran_docs.rs runs
    Then the plain example comes first and a later section shows both calls and the note

  Scenario: Fortran change passes repository checks
    Given the changed head
    When tools/check_pages.py and tools/gate.sh run
    Then the gate ends with GATE GREEN
