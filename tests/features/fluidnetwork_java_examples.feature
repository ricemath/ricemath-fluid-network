Feature: Java documentation of measured inputs
  The scenarios are proved by tests/fluidnetwork_java_examples.rs and java/src/test/java/ExamplesTest.java (run by tools/gate.sh), because this project has no Python test.
  Scenario: Plain calls come first
    Given java/README.md and docs/pages/functions.md
    When their examples and section order are checked
    Then the first plain example has no uncertainty terms, a later section shows plain and measured calls, and plain calls are stated unchanged
  Scenario: Documented Java examples run
    Given the documented Java examples
    When they compile and run against the binding
    Then both calls use one method name and the nominal results have identical bits
  Scenario: Java scope and pages are complete
    Given docs/uncertainty-scope.md and the Java binding
    When coverage and tools/check_pages.py run
    Then every in-scope method has its measured overload and the page checks pass
  Scenario: Completed Java binding passes the final gate
    Given the completed head
    When tools/gate.sh runs offline
    Then it exits 0 and its last line is GATE GREEN
