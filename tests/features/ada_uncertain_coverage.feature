Feature: Ada uncertainty forms cover the C header
  The scenarios are proved by tests/ada_uncertain_coverage.rs (run by cargo test in tools/gate.sh), because this project has no Python test.
  Scenario: coverage passes
    Given the C header and ada/
    When the coverage test runs
    Then it passes because each function with an uncertainty form has one in ada/ or is in the reasoned list
  Scenario: coverage fails on removal
    Given one uncertainty form is removed from a copy of the Ada name list
    When the coverage test runs on it
    Then it fails and names the function
  Scenario: reasons required
    Given the list of functions that cannot have a form
    When the test reads it
    Then each entry has a reason and no reason is "Not written yet"
