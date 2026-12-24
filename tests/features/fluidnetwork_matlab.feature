Feature: MATLAB binding with measured inputs
  The scenarios are proved by matlab/tests/test_measured.m (run by Octave in tools/gate.sh) and tests/matlab_measured_page.rs, because this project has no Python test.
  Scenario: Plain MATLAB compatibility
    Given baseline plain calls for every in-scope MATLAB function
    When numeric and invalid plain inputs run through MEX
    Then signatures, types, result bits, errors and performance remain unchanged
  Scenario: Cross-language reference agreement
    Given tests/data/uncertain_reference.tsv
    When each function receives measured, mixed and exact inputs
    Then nominal bits match the plain call and value, std_dev and gradient agree with the reference
  Scenario: MATLAB variance propagation
    Given independent deviations in input units
    When MATLAB propagates uncertainty
    Then variance equals the sum of squared gradient-weighted deviations and the correlated example follows the gradient
  Scenario: MATLAB input errors
    Given a struct array, a negative, infinite or NaN deviation, or an invalid nominal point
    When the MEX function runs
    Then it rejects the array, names std_dev, or keeps the core error reason
  Scenario: MATLAB limit warnings
    Given a valid nominal input whose interval leaves its range
    When the function runs
    Then it returns the result and warns with ricemath:fluidnetwork:near_limit
  Scenario: MATLAB corners and jumps
    Given a seam inside the interval of a deciding quantity
    When the step is larger than the limit
    Then only the affected output is NaN with a reason
  Scenario: MATLAB usage page
    Given docs/matlab.md
    When its examples and page checks run
    Then the plain call comes first and a later section states unchanged plain calls and independence, shows correlated propagation and explains the double-valued handle limit
  Scenario: Final binding regression gate
    Given the changed head
    When the affected importer tests and tools/gate.sh run offline
    Then all pass and the gate ends with GATE GREEN
