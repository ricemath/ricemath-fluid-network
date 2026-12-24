Plan: add go/uncertain_reference_test.go replaying tests/data/uncertain_reference.tsv (copy in go/testdata/data/ with byte-equality test).
Go has U forms only for the power-law group (HW resistance/loss/rhw, Manning, minor); emitter_flow rows have no Go U form, so they are skipped and counted.
Add Rust-parity tests (errors, warnings, unavailable outputs) and a docs test for docs/go.md; then add the uncertainty section to docs/go.md.
No Python/pytest-bdd in this project (project rule), so Rust-free Go tests prove each criterion.
