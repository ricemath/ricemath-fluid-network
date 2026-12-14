I will reduce the existing batch API change to its 400-line budget.
I will preserve the API, scalar equivalence, and length-error coverage.
I will inspect the current files, trim duplication, and run the focused tests and gate.
The existing tests duplicate both function paths; I am replacing them with one shared test template and exhaustive small-length combinations.
