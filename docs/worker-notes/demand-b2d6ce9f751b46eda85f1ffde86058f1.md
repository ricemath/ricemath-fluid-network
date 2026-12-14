Implement scalar batch APIs with per-lane scalar equivalence and typed length checks.
Read the repository plan and approved sources, then choose arithmetic candidates.
Write failing Rust tests before implementation and keep fixtures unchanged.
Run focused tests and the declared project gate; record candidate choices for the commit.
The new test failed on missing batch exports before implementation. Added two scalar wrappers, typed length checks, and a 64-lane stack kernel; next check tests and document candidate choices.
Focused batch tests pass for f64 and f32 in 0.13 s. Specifications reuse independent scalar fixtures; user pages identify Rust-only batch APIs. Candidate selection and exclusions are recorded in docs/benchmarks.md for the launcher commit message.
