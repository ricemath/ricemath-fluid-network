Port the Rust model types and validation order into the two authorized Go files.
Write Go tests first and verify that missing model symbols fail on the base.
Cover Rust unit cases, slice errors, and both floating-point types; run the project gate.
The supplied head already contains model.go and model_test.go; CodeGraph has zero indexed files, so direct source reads are necessary.
Rust model tests use no fixture files and no model functions occur in values.tsv; checking the existing port and gate before targeted fixes.
