Feature: Excel XLL covers each function with an uncertainty form
  Scenario: every uncertain function is covered
    Given the C header and excel-xll/
    When the coverage test runs
    Then it passes only if every function with an uncertainty form has a _U form or is in the reasoned list
  Scenario: removed form fails the test
    Given one _U form removed from a temporary copy
    When the coverage test runs on the copy
    Then it fails and names the function
  Scenario: exemptions have reasons
    Given the exemption list in the test
    When it is read
    Then each entry has a non-empty reason and no reason is "not written yet"
  Scenario: gate runs coverage test
    Given tools/gate.sh
    When it runs
    Then it runs the coverage test and its last line is GATE GREEN
