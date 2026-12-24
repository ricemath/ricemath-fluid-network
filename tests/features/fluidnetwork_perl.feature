Feature: Perl binding with measured inputs
  The scenarios are proved by perl/t/30-measured.t (run by prove in tools/gate.sh), because this project has no Python test.
  Scenario: Plain Perl compatibility
    Given baseline plain calls for every in-scope Perl function
    When numeric inputs and invalid plain inputs run through the public API
    Then signatures, types, result bits, errors and performance remain unchanged
  Scenario: Perl reference results
    Given tests/data/uncertain_reference.tsv
    When each Perl function receives measured hashes and mixed plain numbers in argument order
    Then nominal bits match the plain call and value, std_dev and gradient agree with the reference
  Scenario: Perl variance propagation
    Given independent deviations in input units
    When Perl propagates uncertainty
    Then variance equals the sum of squared gradient-weighted deviations and the correlated example follows the gradient
  Scenario: Perl input errors
    Given a RiceMath Uncertain object, a negative, infinite or NaN deviation, or an invalid nominal point
    When the public function runs
    Then it reports correlation loss, names std_dev, or keeps the core error reason
  Scenario: Perl limit warnings
    Given a valid nominal input whose two-standard-deviation interval leaves its range
    When the function runs
    Then it returns the result and carp emits near_limit naming the input
  Scenario: Perl corners and jumps
    Given a seam inside the interval of a deciding quantity
    When the step is larger than the limit
    Then only the affected output is undef with a reason
  Scenario: Perl usage page
    Given docs/perl.md
    When its examples and page checks run
    Then the plain call comes first and a later section states unchanged plain calls and independence and shows correlated propagation
  Scenario: Perl regression gate
    Given the changed head
    When the affected importer tests and tools/gate.sh run offline
    Then all pass and the gate ends with GATE GREEN
