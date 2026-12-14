Review finding: gate failed on rustfmt diff in capi/tests/page_examples.rs (long assert! line).
Fix: ran rustfmt on that file; `cargo fmt --check` is now clean.
Next: run page check and the page example tests, then commit.
- 2026-12-14T09:27:36Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: capi/tests/page_examples.rs, docs/worker-notes/demand-7cd99f43a78e478c995dbd3e6fdac893.md.
