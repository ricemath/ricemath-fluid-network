I will reduce the existing batch API change to its 400-line budget.
I will preserve the API, scalar equivalence, and length-error coverage.
I will inspect the current files, trim duplication, and run the focused tests and gate.
The existing tests duplicate both function paths; I am replacing them with one shared test template and exhaustive small-length combinations.
The shared tests pass in 0.17 seconds, including all 256 small-length combinations per function and float type; I am trimming repeated user-page prose to meet the total line count.
Gate found that slice copying violates the panic lint; I restored the iterator copy and simplified scalar dispatch and error formatting instead.
Shared tests also hit the 80-line function lint; inlining the result adapter removes the extra line. The change remains within the total budget.
Clippy passes after separating the reference replay helper; the full gate is now running and the complete change has fewer than 400 added lines.
The gate has passed specs, pages, formatting, Rust clippy, and lint checks; C and binding checks are in progress.
