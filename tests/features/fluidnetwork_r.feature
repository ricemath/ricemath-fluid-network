Feature: R binding with uncertain scalar inputs
  Scenario: Plain R calls remain unchanged
    Given plain inputs and existing invalid numeric cases for every scoped R function
    When the binding runs
    Then the signatures, errors, types and result bits are unchanged and no Imports entry is added
  Scenario: R propagates measured inputs
    Given mixed plain and uncertain S3 inputs in each supported position
    When R evaluates the reference cases
    Then nominal bits equal the plain results and standard deviations follow the full gradient
  Scenario: R preserves correlations across calls
    Given the same uncertain input in two calls
    When the caller subtracts their results
    Then the standard deviation follows the combined derivative and identical calls cancel
  Scenario: R rejects invalid inputs
    Given a negative, infinite or NaN std_dev, an invalid nominal or an uncertain batch element
    When R evaluates each case
    Then the error class names std_dev or the offending input, and a batch element gives a type error
  Scenario: R reports limits and corners
    Given a two-standard-deviation range that crosses a limit
    When R evaluates the call
    Then warning() emits a near_limit condition naming the input
  Scenario: R exposes unavailable outputs
    Given a multi-output call with a jump
    When R returns and prints the result
    Then unavailable fields are NA with printed reasons in unavailable
  Scenario: R binding respects execution guardrails
    Given the affected R binding tests
    When the offline checks run
    Then each new test finishes in under one minute
