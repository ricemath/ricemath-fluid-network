Implement scalar batch APIs with per-lane scalar equivalence and typed length checks.
Read the repository plan and approved sources, then choose arithmetic candidates.
Write failing Rust tests before implementation and keep fixtures unchanged.
Run focused tests and the declared project gate; record candidate choices for the commit.
The new test failed on missing batch exports before implementation. Added two scalar wrappers, typed length checks, and a 64-lane stack kernel; next check tests and document candidate choices.
