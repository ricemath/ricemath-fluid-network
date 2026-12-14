Implement scalar batch APIs with per-lane scalar equivalence and typed length checks.
Read the repository plan and approved sources, then choose arithmetic candidates.
Write failing Rust tests before implementation and keep fixtures unchanged.
Run focused tests and the declared project gate; record candidate choices for the commit.
The new test failed on missing batch exports before implementation. Added two scalar wrappers, typed length checks, and a 64-lane stack kernel; next check tests and document candidate choices.
Focused batch tests pass for f64 and f32 in 0.13 s. Specifications reuse independent scalar fixtures; user pages identify Rust-only batch APIs. Candidate selection and exclusions are recorded in docs/benchmarks.md for the launcher commit message.
The first gate found missing batch user-page entries; those now pass. Clippy found an unused replay count and an oversized test function; split the scenarios and consume replay counts. Existing spec checker accepts only three route declarations, so batch validation references stay under named O/X/P fields.
Workspace clippy passes; eight batch tests pass in 0.19 s. Strengthened fixture batches to mix distinct rows and expanded length checks to longer slices and empty/nonempty mismatches. The gate has passed specifications, user pages, Rust formatting and linting so far.
The strengthened eight tests pass in 0.29 s, and clippy remains clean. Core implementation and tests total 314 lines; no dependencies, Cargo.lock, fixture files, or scalar algorithms changed. Waiting for the full gate and its platform checks.
The gate passed C, JavaScript, Python and shell linting and is running workspace Rust tests. Also checking optimized no-default-features batch tests because operation ordering and exact bits matter in release builds.
Optimized no_std batch tests pass (8 tests, 0.01 s). Final kernel review removed an unnecessary array copy when writing stack lanes to output. Candidate rationale for the launcher commit is in docs/benchmarks.md; Git writes are reserved to the launcher.
The full gate is still compiling workspace tests without a new diagnostic. All focused checks passed; continue waiting for gate completion, then verify the final buffer-copy edit through the gate.
No new gate output during the workspace-test build. The remaining work is full-gate verification; implementation, specifications, pages, candidate rationale and both float-type tests are complete.
The gate found a README function-index requirement in tests/doc_examples.rs. Added unit/method rows for all three new exports. Workspace tests passed through batch, Darcy and demand before that documentation test; rerun the gate with the corrected index.
README index regression passes (18 tests). The final gate rerun has passed the source, fixture, specification, documentation and formatting checks; workspace linting is running on the final kernel.
- 2026-12-14T20:28:14Z launcher: no commit for 60 s; 650 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/benchmarks.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-b2d6ce9f751b46eda85f1ffde86058f1.md, go/README.md, python/README.md, spec/darcy.yaml.
Full-gate verification continues on the final files; no further code changes are pending.
