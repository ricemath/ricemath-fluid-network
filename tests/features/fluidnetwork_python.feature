Feature: Python binding with uncertain scalar inputs
  Scenario: Plain Python calls remain unchanged
    Given plain inputs
    When the binding runs
    Then the result is the plain float and no uncertainty attribute is read
  Scenario: Python propagates measured inputs
    Given mixed numeric and measured inputs
    When Python evaluates the reference cases
    Then nominal bits match plain calls and variance follows the gradient
  Scenario: Python preserves correlations across calls
    Given a shared measured input
    When two call results are subtracted
    Then the difference uses the combined derivative
  Scenario: Python rejects invalid inputs
    Given a negative, infinite or NaN std_dev or an uncertain batch element
    When Python evaluates each case
    Then the error names std_dev or a type error is raised
  Scenario: Python reports limits and corners
    Given an input whose interval leaves its range
    When propagation runs
    Then NearLimitWarning is issued
  Scenario: Python exposes unavailable outputs
    Given a multi-field result
    When Python returns it
    Then unavailable fields are None with reasons
  Scenario: Python binding respects compatibility and execution guardrails
    Given the stub
    When it is checked
    Then the plain signature precedes the uncertain overload
