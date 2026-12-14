Review finding: gate failed on rustfmt diff in capi/tests/page_examples.rs (long assert! line).
Fix: ran rustfmt on that file; `cargo fmt --check` is now clean.
Next: run page check and the page example tests, then commit.
