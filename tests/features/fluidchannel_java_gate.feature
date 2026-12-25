# Scenarios proved by tests/java_docs.rs and by the Java tests that tools/gate.sh runs (DocsExampleTest, ScopeTest, PropagateTest, ReplayTest).
Feature: Java measured calls, documents and gate
  Scenario: Present plain calls first
    Given java/README.md
    When its headings and examples are checked
    Then the quick start has no uncertainty terms, a later section shows both calls and the README states that plain calls do not change

  Scenario: Run documented Java examples
    Given the documented plain and measured examples
    When they compile and run against the binding
    Then the plain call needs no uncertainty types and the measured call has the same name, argument order and nominal bits

  Scenario: Verify scoped Java coverage
    Given docs/uncertainty-scope.md and the Java binding
    When coverage and gate integration are checked
    Then every scoped method has a Propagate method and the gate runs the Java tests and replays tests/data/uncertain_reference.tsv

  Scenario: Pass the offline gate
    Given the completed head
    When tools/gate.sh runs offline
    Then it exits 0 and its last line is GATE GREEN
