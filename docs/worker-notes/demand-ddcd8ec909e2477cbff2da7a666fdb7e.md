Port the Rust model types and validation helpers into the two assigned Go files.
Write Go tests first, preserving validation order and error input names.
Use existing generated fixtures and replay helpers where the Rust model tests do.
Run focused Go tests and the declared project gate; leave git writes to the launcher.
Read Rust model and existing Go helpers; model unit tests use no fixtures and values.tsv has no model rows. Wrote dual-precision validation tests first; checking the expected missing-symbol failure before implementation.
Confirmed the tests fail with undefined model symbols before implementation. Added model types and ordered checks; focused race tests pass for float32 and float64. Full gate is running.
