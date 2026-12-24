Feature: Uncertain inputs across the bindings: documentation and acceptance
  Scenario: Documentation introduces plain calls first
    Given each required page for a present language
    When its content is checked
    Then the first example uses plain numbers and a later section shows plain and measured calls side by side
  Scenario: Examples match binding behavior
    Given the documented examples
    When they are checked against the bindings
    Then the order, units, exact inputs, warnings and unavailable outputs match
  Scenario: All scoped functions satisfy the owner criteria
    Given docs/uncertainty-scope.md and the language directories present
    When offline acceptance checks run
    Then every scoped function is covered by a binding with no new uncertainty dependency
  Scenario: Generated files and pages meet repository requirements
    Given the combined changes
    When the page checker runs
    Then the pages pass
  Scenario: Combined changes respect execution guardrails
    Given the complete change
    When verification runs
    Then each new test is fast and the Petri net is unchanged
  Scenario: Offline repository gate passes
    Given the completed head
    When tools/gate.sh runs offline
    Then it exits 0 and its last line is GATE GREEN
