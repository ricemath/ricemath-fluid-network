Port the Rust model types and validation order into the two authorized Go files.
Write Go tests first and verify that missing model symbols fail on the base.
Cover Rust unit cases, slice errors, and both floating-point types; run the project gate.
The supplied head already contains model.go and model_test.go; CodeGraph has zero indexed files, so direct source reads are necessary.
Rust model tests use no fixture files and no model functions occur in values.tsv; checking the existing port and gate before targeted fixes.
Focused race tests are running; checked the implementation against Rust and formatted the authorized files.
Added edge tests for exact tank error precedence and valid networks with only fixed heads; no fixture replay exists in the Rust model tests.
Initial focused race tests passed. The gate passed Rust lint, tests, no_std tests, docs, and fixture checks; Go checks are next.
Gate stopped at staticcheck because its default cache is read-only; rerun with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp.
All five focused race tests pass for float32 and float64. Omitting model.go produces undefined model symbols, confirming the tests require the port.
Writable-cache gate passed Go build, vet, formatting, staticcheck, and golangci-lint with zero issues; race tests and cross builds are finishing.
All Go race tests passed and benchmark invocation passed; the gate is compiling the required cross targets with cold temporary caches.
Complete: tools/gate.sh exited 0 with final line GATE GREEN using writable temporary caches. Focused model race tests pass, and the missing-implementation compile check fails as expected.
