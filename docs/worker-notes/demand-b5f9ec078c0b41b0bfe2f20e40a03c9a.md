I will inspect the repository plan and Python number forms already on this checkout.
I will fix the reported refurb issue and any focused test failures within the task scope.
I will preserve the existing API and generated-file workflow, then run focused checks, not the whole gate.
The existing 20-function checks and generator check pass; targeted refurb reports no findings. The page has two contradictory Number types sections; I will consolidate them and test that requirement.
Added a page-uniqueness assertion and observed it fail, then merged the two sections. Removed an unreachable integer validation branch already covered by the strict int check. Ruff and lint-standard checks pass; broad refurb finds four diagnostics in untouched files, while the task implementation is clean.
