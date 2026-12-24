# Scenarios proved by tests/java_gate.rs (cargo test --test java_gate) and the Java steps of tools/gate.sh.
Feature: Measured inputs in Java, documents and gate
  Scenario: Present plain calls first
    Given java/README.md and applicable user pages
    When their examples and headings are checked
    Then the plain introduction has no uncertainty term and a later section shows both calls and says plain calls do not change

  Scenario: Run documented Java examples
    Given the documented Java examples
    When they compile and run against the completed binding
    Then the plain example needs no uncertainty types and the measured example has matching nominal result bits

  Scenario: Verify scoped Java coverage
    Given docs/uncertainty-scope.md and the completed Java binding
    When coverage and gate integration are checked
    Then every scoped method has a measured overload and a Propagate method and the gate replays tests/data/uncertain_reference.tsv

  Scenario: Verify generated files and pages
    Given the completed change
    When repository generators and tools/check_pages.py run
    Then generated outputs are current and the page checks pass

  Scenario: Check combined change limits
    Given the combined change
    When its scope and resource limits are checked
    Then only permitted paths changed and no code or comment names a build machine

  Scenario: Pass the offline gate
    Given the completed head
    When tools/gate.sh runs offline
    Then it exits 0 and its last line is GATE GREEN

  Scenario: Preserve owner guardrails
    Given the completed head
    When new tests and repository checks run
    Then each new test finishes in under one minute and the Petri net is unchanged
